use actix_web::{body::to_bytes, http::StatusCode};
use sqlpage::AppState;
use sqlpage::webserver::{database::SupportedDatabase, make_placeholder};
use sqlx::executor::Executor as _;

use crate::common::{make_app_data_from_config, response_with, response_with_data, test_config};

async fn assert_sql_response(path: &str, expected_status: StatusCode) {
    let response = match response_with(path, test_config()).await {
        Ok(response) => response.into_parts().1,
        Err(error) => error.error_response(),
    };
    assert_eq!(response.status(), expected_status, "{path}");
    let body = to_bytes(response.into_body()).await.unwrap();
    let body = String::from_utf8(body.to_vec()).unwrap();
    assert!(!body.contains("SQLPAGE_SOURCE_CANARY"), "{path}: {body}");
    if expected_status == StatusCode::OK {
        assert!(body.starts_with("<!DOCTYPE html>"), "{path}: {body}");
        assert!(body.contains("SQL executed"), "{path}: {body}");
    }
}

#[actix_web::test]
async fn mixed_case_sql_file_is_executed() {
    assert_sql_response("/tests/core/mixed_case.%53ql", StatusCode::OK).await;
}

#[actix_web::test]
async fn trailing_space_sql_path_is_forbidden() {
    assert_sql_response("/tests/core/sql_source.sql%20", StatusCode::FORBIDDEN).await;
}

#[cfg(windows)]
async fn assert_windows_alias_response(path: &str, expected_status: StatusCode) {
    // Establish that this spelling really reaches the SQL source on this filesystem.
    let source = std::fs::read(path.strip_prefix('/').unwrap()).unwrap();
    assert_eq!(source, include_bytes!("sql_source.sql"));
    assert_sql_response(path, expected_status).await;
}

#[cfg(windows)]
#[actix_web::test]
async fn windows_mixed_case_sql_alias_is_executed() {
    assert_windows_alias_response("/tests/core/sql_source.SQL", StatusCode::OK).await;
}

#[cfg(windows)]
#[actix_web::test]
async fn windows_trailing_dot_sql_alias_is_forbidden() {
    assert_windows_alias_response("/tests/core/sql_source.sql.", StatusCode::FORBIDDEN).await;
}

#[cfg(windows)]
#[actix_web::test]
async fn windows_ntfs_stream_sql_alias_is_forbidden() {
    assert_windows_alias_response("/tests/core/sql_source.sql::$DATA", StatusCode::FORBIDDEN).await;
}

#[actix_web::test]
async fn database_file_path_aliases_are_not_resolved() {
    let stored_path = "keys_alias/secret.sql";
    let mut config = test_config();
    if config.database_url.starts_with("sqlite") {
        config.database_url =
            "sqlite://file:test_database_file_path_aliases?mode=memory&cache=shared".to_string();
    }
    let state = AppState::init(&config).await.unwrap();
    // Only engines whose default collation folds these aliases reach the exact
    // path check. SQLite needs an explicit NOCASE column to fold them.
    let aliases: &[(&str, &str)] = match state.db.info.database_type {
        SupportedDatabase::Sqlite => {
            state
                .db
                .connection
                .execute(
                    "CREATE TABLE sqlpage_files(path VARCHAR(255) NOT NULL PRIMARY KEY COLLATE NOCASE, \
                     contents BLOB, last_modified TIMESTAMP DEFAULT CURRENT_TIMESTAMP)",
                )
                .await
                .unwrap();
            &[
                ("KEYS_ALIAS/SECRET.SQL", "KEYS_ALIAS/SECRET.SQL"),
                (
                    "\u{212A}eys_alias/secret.sql",
                    "%E2%84%AAeys_alias/secret.sql",
                ),
            ]
        }
        SupportedDatabase::MySql => &[
            ("KEYS_ALIAS/SECRET.SQL", "KEYS_ALIAS/SECRET.SQL"),
            ("k\u{e9}ys_alias/secret.sql", "k%C3%A9ys_alias/secret.sql"),
        ],
        SupportedDatabase::Mssql => &[("KEYS_ALIAS/SECRET.SQL", "KEYS_ALIAS/SECRET.SQL")],
        _ => return,
    };
    super::store_file_in_db(
        &state,
        stored_path,
        b"select 'text' as component, 'SQL executed' as contents;",
    )
    .await;
    let data = make_app_data_from_config(config).await.unwrap();

    let lookup_sql = format!(
        "SELECT path FROM sqlpage_files WHERE path = {}",
        make_placeholder(state.db.info.kind, 1)
    );
    for &(alias, url) in aliases {
        let resolved = sqlx::query_as::query_as::<_, (String,)>(&lookup_sql)
            .bind(alias)
            .fetch_optional(&state.db.connection)
            .await
            .unwrap();
        assert_eq!(
            resolved.as_ref().map(|(path,)| path.as_str()),
            Some(stored_path),
            "the database collation must resolve {alias:?} to the stored path"
        );

        let response = response_with_data(format!("/{url}"), data.clone())
            .await
            .unwrap()
            .into_parts()
            .1;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{url}");
        let body = to_bytes(response.into_body()).await.unwrap();
        assert!(
            !String::from_utf8_lossy(&body).contains("SQL executed"),
            "{url}"
        );
    }
}
