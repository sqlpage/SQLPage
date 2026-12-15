//! SQL locations refer to the cached file that was executed. A database offset
//! belongs to the rewritten statement and cannot identify an authored token.
use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use serde::Serialize;
use sqlparser::dialect::Dialect;
use sqlparser::keywords::Keyword;
use sqlparser::parser::ParserError;
use sqlparser::tokenizer::{Location, Span, Token, Tokenizer, TokenizerError, Whitespace};

use super::sql::{SourceSpan, SqlFile};
use super::sqlpage_functions::functions::SqlPageFunctionName;
use crate::diagnostic::Annotation;

#[derive(Debug, Clone)]
pub(crate) enum SqlLocation {
    Token(Location),
    TokenSpan(Span),
    StatementStart(Location),
    StatementSpan(Span),
}

impl SqlLocation {
    pub(super) fn for_span(span: Span) -> Option<Self> {
        (span.start.line > 0 && span.start.column > 0 && span.end > span.start)
            .then_some(Self::TokenSpan(span))
    }

    pub(super) fn at_span(error: anyhow::Error, span: Span) -> anyhow::Error {
        if Annotation::<Self>::find(&error).is_none()
            && let Some(location) = Self::for_span(span)
        {
            return Annotation::attach(location, error);
        }
        error
    }

    fn lines(&self) -> (usize, usize) {
        match *self {
            Self::Token(p) | Self::StatementStart(p) => {
                let line = usize::try_from(p.line).unwrap_or(1);
                (line.saturating_sub(2).max(1), line.saturating_add(1))
            }
            Self::TokenSpan(span) => {
                let start = usize::try_from(span.start.line).unwrap_or(1);
                let end = usize::try_from(span.end.line).unwrap_or(start);
                (start.saturating_sub(2).max(1), end.saturating_add(1))
            }
            Self::StatementSpan(span) => (
                usize::try_from(span.start.line).unwrap_or(1),
                usize::try_from(span.end.line).unwrap_or(1),
            ),
        }
    }
}

impl From<SourceSpan> for SqlLocation {
    fn from(span: SourceSpan) -> Self {
        Self::StatementSpan(Span::new(
            Location::new(span.start.line as u64, span.start.column as u64),
            Location::new(span.end.line as u64, span.end.column as u64),
        ))
    }
}

impl fmt::Display for SqlLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token(p) | Self::TokenSpan(Span { start: p, .. }) => {
                write!(f, "Line {}, column {}", p.line, p.column)
            }
            Self::StatementStart(p) => write!(f, "Statement starts on line {}", p.line),
            Self::StatementSpan(span) if span.start.line == span.end.line => {
                write!(f, "Line {}", span.start.line)
            }
            Self::StatementSpan(span) => write!(f, "Lines {}–{}", span.start.line, span.end.line),
        }
    }
}

#[derive(Debug)]
pub(crate) enum ParseFailure {
    Tokenizer(TokenizerError),
    Statement { error: ParserError, start: Location },
}

impl ParseFailure {
    pub(super) fn location(&self) -> SqlLocation {
        match self {
            Self::Tokenizer(error) => SqlLocation::Token(error.location),
            Self::Statement { start, .. } => SqlLocation::StatementStart(*start),
        }
    }

    pub(crate) fn message(&self) -> std::borrow::Cow<'_, str> {
        match self {
            Self::Tokenizer(error) => (&error.message).into(),
            Self::Statement {
                error: ParserError::ParserError(message),
                ..
            } => message.into(),
            Self::Statement { error, .. } => error.to_string().into(),
        }
    }
}

impl fmt::Display for ParseFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Tokenizer(_) => "Could not tokenize SQL",
            Self::Statement { .. } => "Could not parse SQL statement",
        })
    }
}

impl std::error::Error for ParseFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Tokenizer(error) => error,
            Self::Statement { error, .. } => error,
        })
    }
}

#[derive(Debug, Clone)]
pub(crate) struct SqlSource {
    pub path: PathBuf,
    pub text: Arc<str>,
    pub location: SqlLocation,
}

impl SqlSource {
    pub(crate) fn new(file: &SqlFile, location: SqlLocation) -> Self {
        Self {
            path: file.source_path.clone(),
            text: file.source.clone(),
            location,
        }
    }

    pub(crate) fn is_attached_to(error: &anyhow::Error) -> bool {
        Annotation::<Self>::find(error).is_some()
    }

    pub(crate) fn attach(
        error: anyhow::Error,
        file: &SqlFile,
        location: SqlLocation,
    ) -> anyhow::Error {
        if Self::is_attached_to(&error) {
            error
        } else {
            Annotation::attach(Self::new(file, location), error)
        }
    }
}

/// Context captured where a `SQLPage` function is evaluated, before the
/// enclosing statement adds its own context.
#[derive(Debug)]
pub(crate) struct FunctionFailure {
    pub(crate) function: SqlPageFunctionName,
    pub(super) name_span: Span,
}

impl fmt::Display for FunctionFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "In {}", self.function)
    }
}

impl fmt::Display for SqlSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.path.display(), self.location)
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct SourceLine {
    number: usize,
    marked: bool,
    parts: Vec<SourcePart>,
}

#[derive(Debug, Serialize)]
struct SourcePart {
    class: &'static str,
    text: String,
    marked: bool,
    in_statement: bool,
}

impl SourceLine {
    pub(crate) fn text(&self) -> String {
        self.parts.iter().map(|p| p.text.as_str()).collect()
    }
}

pub(crate) fn excerpt(
    source: &str,
    dialect: Option<&dyn Dialect>,
    location: &SqlLocation,
) -> Vec<SourceLine> {
    source_lines(source, dialect, location, location.lines())
}

pub(crate) fn full_source(
    source: &str,
    dialect: &dyn Dialect,
    location: &SqlLocation,
) -> Vec<SourceLine> {
    source_lines(source, Some(dialect), location, (1, usize::MAX))
}

fn source_lines(
    source: &str,
    dialect: Option<&dyn Dialect>,
    location: &SqlLocation,
    (start, end): (usize, usize),
) -> Vec<SourceLine> {
    let mut tokens = Vec::new();
    // At a lexical error the successfully tokenized prefix is still available.
    if let Some(dialect) = dialect {
        let _ = Tokenizer::new(dialect, source).tokenize_with_location_into_buf(&mut tokens);
    }
    let mut tokens = tokens.iter().peekable();
    source
        .split('\n')
        .enumerate()
        .skip(start.saturating_sub(1))
        .take(end.saturating_sub(start) + 1)
        .map(|(index, line)| {
            let number = index + 1;
            let mut parts: Vec<SourcePart> = Vec::new();
            for (col, ch) in line.trim_end_matches('\r').chars().enumerate() {
                let point = Location::new(number as u64, col as u64 + 1);
                while tokens.peek().is_some_and(|t| t.span.end <= point) {
                    tokens.next();
                }
                let marked = match location {
                    SqlLocation::Token(p) => *p == point,
                    SqlLocation::TokenSpan(span) => span.start <= point && point < span.end,
                    _ => false,
                };
                let in_statement = matches!(location,
                    SqlLocation::StatementSpan(span) if span.start <= point && point < span.end
                );
                let class = match tokens
                    .peek()
                    .filter(|t| !marked && t.span.start <= point)
                    .map(|t| &t.token)
                {
                    Some(Token::Word(w)) if w.keyword != Keyword::NoKeyword => {
                        "text-purple fw-semibold"
                    }
                    Some(Token::SingleQuotedString(_) | Token::DollarQuotedString(_)) => {
                        "text-teal"
                    }
                    Some(Token::Number(..) | Token::Placeholder(_)) => "text-blue",
                    Some(Token::Whitespace(
                        Whitespace::SingleLineComment { .. } | Whitespace::MultiLineComment(_),
                    )) => "text-secondary",
                    _ => "",
                };
                if let Some(last) = parts.last_mut()
                    && last.class == class
                    && last.marked == marked
                    && last.in_statement == in_statement
                {
                    last.text.push(ch);
                } else {
                    parts.push(SourcePart {
                        class,
                        text: ch.to_string(),
                        marked,
                        in_statement,
                    });
                }
            }
            SourceLine {
                number,
                marked: match location {
                    SqlLocation::Token(p) | SqlLocation::StatementStart(p) => {
                        p.line == number as u64
                    }
                    SqlLocation::TokenSpan(span) => {
                        span.start.line == number as u64 || parts.iter().any(|part| part.marked)
                    }
                    SqlLocation::StatementSpan(_) => false,
                },
                parts,
            }
        })
        .collect()
}
