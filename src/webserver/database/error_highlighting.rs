use std::path::{Path, PathBuf};

use sqlparser::tokenizer::Location;
use sqlx::postgres::{PgDatabaseError, PgErrorPosition};
use sqlx::sqlite::SqliteError;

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
    query_kind: QueryKind,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum QueryKind {
    Sent,
    /// Migrations can also fail while `SQLx` is updating its metadata tables.
    Migration,
}

pub(crate) enum DriverQueryPosition<'a> {
    Sent(SqlLocation),
    Internal {
        query: &'a str,
        location: SqlLocation,
    },
}

fn byte_offset(source: &str, offset: usize) -> Option<SqlLocation> {
    let prefix = source.get(..offset)?;
    let line = u64::try_from(prefix.bytes().filter(|b| *b == b'\n').count()).ok()? + 1;
    let column = u64::try_from(prefix.rsplit('\n').next()?.chars().count()).ok()? + 1;
    Some(SqlLocation::Token(Location::new(line, column)))
}

fn postgres_position(source: &str, position: usize) -> Option<SqlLocation> {
    // PostgreSQL returns a one-based character index, including end of input.
    let offset = source
        .char_indices()
        .map(|(index, _)| index)
        .chain(std::iter::once(source.len()))
        .nth(position.checked_sub(1)?)?;
    byte_offset(source, offset)
}

pub(super) fn driver_query_position<'a>(
    sql: &str,
    error: &'a sqlx::error::Error,
) -> Option<DriverQueryPosition<'a>> {
    let sqlx::error::Error::Database(native) = error else {
        return None;
    };
    if let Some(pg) = native.try_downcast_ref::<PgDatabaseError>() {
        return match pg.position()? {
            PgErrorPosition::Original(position) => {
                postgres_position(sql, position).map(DriverQueryPosition::Sent)
            }
            PgErrorPosition::Internal { position, query } => Some(DriverQueryPosition::Internal {
                query,
                location: postgres_position(query, position)?,
            }),
        };
    }
    if native.try_downcast_ref::<SqliteError>().is_some() {
        return byte_offset(sql, native.offset()?).map(DriverQueryPosition::Sent);
    }
    None
}

impl std::fmt::Display for NiceDatabaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\nFile: {}", self.db_err, self.source_file.display())?;
        if let Some(location) = self.location() {
            write!(f, " ({location})")?;
        }
        let driver_position = self.driver_position();
        if self.query_kind == QueryKind::Sent {
            f.write_str("\n\nSQL sent to database")?;
            if let Some(DriverQueryPosition::Sent(location)) = &driver_position {
                write!(f, " ({location})")?;
            }
        } else {
            f.write_str("\n\nMigration SQL")?;
        }
        write!(f, "\n{}", self.query)?;
        if let Some(DriverQueryPosition::Internal { query, location }) = driver_position {
            write!(
                f,
                "\n\nSQL generated inside PostgreSQL ({location})\n{query}"
            )?;
        }
        Ok(())
    }
}

impl NiceDatabaseError {
    pub(crate) fn location(&self) -> Option<SqlLocation> {
        self.query_position.map(SqlLocation::from)
    }

    pub(crate) fn driver_position(&self) -> Option<DriverQueryPosition<'_>> {
        if self.query_kind == QueryKind::Sent {
            driver_query_position(&self.query, &self.db_err)
        } else {
            None
        }
    }
}

impl std::error::Error for NiceDatabaseError {}

/// Display a database error without any position information
#[must_use]
pub(super) fn display_db_error(
    source_file: &Path,
    query: &str,
    db_err: sqlx::error::Error,
    query_kind: QueryKind,
) -> anyhow::Error {
    anyhow::Error::new(NiceDatabaseError {
        source_file: source_file.to_path_buf(),
        source: None,
        db_err,
        query: query.to_string(),
        query_position: None,
        query_kind,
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
        query_kind: QueryKind::Sent,
    })
}

#[test]
fn driver_offsets_use_their_own_units() {
    let source = "SELECT 'é',\n    bad_token";
    let bad_token = source.find("bad_token").unwrap();
    let char_position = source[..bad_token].chars().count() + 1;
    for location in [
        byte_offset(source, bad_token),
        postgres_position(source, char_position),
    ] {
        assert_eq!(location.unwrap().to_string(), "Line 2, column 5");
    }
    assert!(byte_offset("é", 1).is_none());
    assert!(postgres_position("é", 0).is_none());
    assert!(postgres_position("é", 3).is_none());
    assert_eq!(
        postgres_position("é", 2).unwrap().to_string(),
        "Line 1, column 2"
    );
}
