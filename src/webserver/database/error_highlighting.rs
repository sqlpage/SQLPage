use std::path::{Path, PathBuf};

use super::diagnostic::SqlLocation;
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

impl std::fmt::Display for NiceDatabaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\nFile: {}", self.db_err, self.source_file.display())?;
        if let Some(location) = self.location() {
            write!(f, " ({location})")?;
        }
        write!(
            f,
            "\n\nThe SQL statement sent by SQLPage was:\n{}",
            self.query
        )
    }
}

impl NiceDatabaseError {
    pub(crate) fn location(&self) -> Option<SqlLocation> {
        self.query_position.map(SqlLocation::from)
    }
}

impl std::error::Error for NiceDatabaseError {}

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

/// Display a database error with the authored statement's location.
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
