//! SQL locations refer to the cached file that was executed. A database offset
//! belongs to the rewritten statement and cannot identify an authored token.
use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use serde::Serialize;
use sqlparser::dialect::Dialect;
use sqlparser::keywords::Keyword;
use sqlparser::tokenizer::{Location, Span, Token, Tokenizer, Whitespace};

use super::error_highlighting::NiceDatabaseError;
use super::sql::{SourceSpan, SqlFile};
use super::sqlpage_functions::functions::SqlPageFunctionName;

#[derive(Debug, Clone)]
pub(crate) enum SqlLocation {
    Token(Location),
    TokenSpan(Span),
    StatementStart(Location),
    Lines(usize, usize),
}

impl SqlLocation {
    fn lines(&self) -> (usize, usize) {
        match *self {
            Self::Token(p) | Self::TokenSpan(Span { start: p, .. }) | Self::StatementStart(p) => {
                let line = usize::try_from(p.line).unwrap_or(1);
                (line.saturating_sub(2).max(1), line.saturating_add(1))
            }
            Self::Lines(start, end) => (start, end),
        }
    }
}

impl From<SourceSpan> for SqlLocation {
    fn from(span: SourceSpan) -> Self {
        Self::Lines(span.start.line, span.end.line)
    }
}

impl fmt::Display for SqlLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token(p) | Self::TokenSpan(Span { start: p, .. }) => {
                write!(f, "Line {}, column {}", p.line, p.column)
            }
            Self::StatementStart(p) => write!(f, "Statement starts on line {}", p.line),
            Self::Lines(start, end) if start == end => write!(f, "Line {start}"),
            Self::Lines(start, end) => write!(f, "Lines {start}–{end}"),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ParseFailure {
    pub title: String,
    pub location: SqlLocation,
}

impl fmt::Display for ParseFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.title)
    }
}

impl std::error::Error for ParseFailure {}

#[derive(Debug, Clone)]
pub(crate) struct CachedFileError {
    pub cause: Arc<anyhow::Error>,
    pub source: SqlSource,
}

#[derive(Debug, Clone)]
pub(crate) struct SqlSource {
    pub path: PathBuf,
    pub text: Arc<str>,
    pub location: SqlLocation,
}

impl SqlSource {
    pub(super) fn new(file: &SqlFile, location: SqlLocation) -> Self {
        Self {
            path: file.source_path.clone(),
            text: file.source.clone(),
            location,
        }
    }

    pub(super) fn is_attached_to(error: &anyhow::Error) -> bool {
        error.is::<CachedFileError>() || error.is::<Self>() || error.is::<NiceDatabaseError>()
    }
}

/// Context captured where a `SQLPage` function is evaluated, before the
/// enclosing statement adds its own context.
#[derive(Debug)]
pub(crate) struct FunctionFailure {
    pub(crate) function: SqlPageFunctionName,
    pub(crate) message: String,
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

impl fmt::Display for CachedFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.cause.is::<SqlLocation>() {
            // The cause already supplies the location.
            self.source.path.display().fmt(f)
        } else {
            self.source.fmt(f)
        }
    }
}

impl std::error::Error for CachedFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.cause.as_ref().as_ref())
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
}

impl SourceLine {
    pub(crate) fn text(&self) -> String {
        self.parts.iter().map(|p| p.text.as_str()).collect()
    }
}

pub(crate) fn excerpt(
    source: &str,
    dialect: &dyn Dialect,
    location: &SqlLocation,
) -> Vec<SourceLine> {
    let (start, end) = location.lines();
    let mut tokens = Vec::new();
    // At a lexical error the successfully tokenized prefix is still available.
    let _ = Tokenizer::new(dialect, source).tokenize_with_location_into_buf(&mut tokens);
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
                let class = match tokens
                    .peek()
                    .filter(|t| t.span.start <= point)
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
                let marked = match location {
                    SqlLocation::Token(p) => *p == point,
                    SqlLocation::TokenSpan(span) => span.start <= point && point < span.end,
                    _ => false,
                };
                if let Some(last) = parts.last_mut()
                    && last.class == class
                    && last.marked == marked
                {
                    last.text.push(ch);
                } else {
                    parts.push(SourcePart {
                        class,
                        text: ch.to_string(),
                        marked,
                    });
                }
            }
            SourceLine {
                number,
                marked: matches!(location, SqlLocation::Token(p) | SqlLocation::TokenSpan(Span { start: p, .. }) | SqlLocation::StatementStart(p) if p.line == number as u64),
                parts,
            }
        })
        .collect()
}
