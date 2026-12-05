use std::{
    fmt::Write,
    path::{Path, PathBuf},
};

use super::sql::SourceSpan;

#[derive(Debug)]
pub(crate) struct NiceDatabaseError {
    pub source: Option<std::sync::Arc<str>>,
    /// The source file that contains the query.
    pub source_file: PathBuf,
    /// The error that occurred.
    pub db_err: sqlx::error::Error,
    /// The query that was executed.
    pub query: String,
    /// The start location of the query in the source file, if the query was extracted from a larger file.
    query_position: Option<SourceSpan>,
}

fn write_source_position_info(
    f: &mut std::fmt::Formatter<'_>,
    source_file: &Path,
    query_position: Option<SourceSpan>,
) -> Result<(), std::fmt::Error> {
    write!(f, "\n{}", source_file.display())?;
    if let Some(query_position) = query_position {
        let start_line = query_position.start.line;
        let end_line = query_position.end.line;
        if start_line == end_line {
            write!(f, ": line {start_line}")?;
        } else {
            write!(f, ": lines {start_line} to {end_line}")?;
        }
    }
    Ok(())
}

impl std::fmt::Display for NiceDatabaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "In \"{}\": The following error occurred while executing an SQL statement:\n{}\n\nThe SQL statement sent by SQLPage was:\n",
            self.source_file.display(),
            self.db_err
        )?;
        if let sqlx::error::Error::Database(db_err) = &self.db_err {
            let Some(mut offset) = db_err.offset() else {
                write!(f, "{}", self.query)?;
                self.show_position_info(f)?;
                return Ok(());
            };
            for line in self.query.lines() {
                if offset > line.len() {
                    offset -= line.len() + 1;
                } else {
                    highlight_line_offset(f, line, offset);
                    self.show_position_info(f)?;
                    break;
                }
            }
            Ok(())
        } else {
            write!(f, "{}", self.query)?;
            self.show_position_info(f)?;
            Ok(())
        }
    }
}

impl NiceDatabaseError {
    pub(crate) fn location(&self) -> Option<super::diagnostic::SqlLocation> {
        self.query_position
            .map(|span| super::diagnostic::SqlLocation::Lines(span.start.line, span.end.line))
    }

    fn show_position_info(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write_source_position_info(f, &self.source_file, self.query_position)
    }
}

impl std::error::Error for NiceDatabaseError {}

#[derive(Debug)]
struct NicePositionedError {
    source_file: PathBuf,
    query_position: SourceSpan,
    error: anyhow::Error,
}

impl std::fmt::Display for NicePositionedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "In \"{}\": {:#}", self.source_file.display(), self.error)?;
        write_source_position_info(f, &self.source_file, Some(self.query_position))
    }
}

impl std::error::Error for NicePositionedError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.error.as_ref())
    }
}

pub(super) fn is_positioned_error(error: &anyhow::Error) -> bool {
    error.downcast_ref::<NicePositionedError>().is_some()
}

/// Display a database error without any position information
#[must_use]
pub(super) fn display_db_error(
    source_file: &Path,
    query: &str,
    db_err: sqlx::error::Error,
) -> anyhow::Error {
    anyhow::Error::new(NiceDatabaseError {
        source_file: source_file.to_path_buf(),
        source: None,
        db_err,
        query: query.to_string(),
        query_position: None,
    })
}

/// Display a database error with a highlighted line and character offset.
#[must_use]
pub(super) fn display_stmt_db_error(
    file: &super::SqlFile,
    query: &str,
    query_position: SourceSpan,
    db_err: sqlx::error::Error,
) -> anyhow::Error {
    anyhow::Error::new(NiceDatabaseError {
        source_file: file.source_path.clone(),
        source: Some(file.source.clone()),
        db_err,
        query: query.to_owned(),
        query_position: Some(query_position),
    })
}

#[must_use]
pub(super) fn display_stmt_error(
    source_file: &Path,
    query_position: SourceSpan,
    error: anyhow::Error,
) -> anyhow::Error {
    anyhow::Error::new(NicePositionedError {
        source_file: source_file.to_path_buf(),
        query_position,
        error,
    })
}

/// Highlight a line with a character offset.
pub(super) fn highlight_line_offset<W: Write>(msg: &mut W, line: &str, offset: usize) {
    writeln!(msg, "{line}").unwrap();
    writeln!(msg, "{}⬆️", " ".repeat(offset)).unwrap();
}

#[test]
fn test_display_stmt_error_includes_file_and_line() {
    let err = display_stmt_error(
        Path::new("example.sql"),
        SourceSpan {
            start: super::sql::SourceLocation {
                line: 12,
                column: 3,
            },
            end: super::sql::SourceLocation {
                line: 12,
                column: 17,
            },
        },
        anyhow::anyhow!("boom"),
    );
    let message = err.to_string();
    assert!(message.contains("In \"example.sql\": boom"));
    assert!(message.contains("example.sql: line 12"));
}

#[test]
fn test_display_stmt_error_includes_error_chain() {
    let err = display_stmt_error(
        Path::new("example.sql"),
        SourceSpan {
            start: super::sql::SourceLocation { line: 4, column: 1 },
            end: super::sql::SourceLocation {
                line: 4,
                column: 20,
            },
        },
        anyhow::anyhow!("native database error").context("Failed to set variable x"),
    );
    let message = err.to_string();
    assert!(message.contains("Failed to set variable x: native database error"));
}
