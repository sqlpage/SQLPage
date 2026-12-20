use actix_web::{body::to_bytes, http::StatusCode};
use sqlpage::{AppState, webserver::database::SupportedDatabase};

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
    let mut config = test_config();
    if config.database_url.contains("memory") {
        config.database_url =
            "sqlite://file:test_database_file_path_aliases?mode=memory&cache=shared".to_string();
    }
    let state = AppState::init(&config).await.unwrap();
    if state.db.info.database_type == SupportedDatabase::Oracle {
        return;
    }
    super::store_file_in_db(
        &state,
        "path_alias/secret.sql",
        b"select 'text' as component, 'SQL executed' as contents;",
    )
    .await;
    let data = make_app_data_from_config(config).await.unwrap();

    for alias in ["path_alias/SECRET.SQL", "p%C3%A1th_alias/secret.sql"] {
        let response = response_with_data(format!("/{alias}"), data.clone())
            .await
            .unwrap()
            .into_parts()
            .1;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{alias}");
        let body = to_bytes(response.into_body()).await.unwrap();
        assert!(
            !String::from_utf8_lossy(&body).contains("SQL executed"),
            "{alias}"
        );
    }
}
