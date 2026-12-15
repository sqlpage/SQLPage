use crate::common::{make_app_data_from_config, request_for, send_request, test_config};
use actix_web::http::{StatusCode, header};
use actix_web::web::Data;
use sqlpage::{AppState, webserver::database::SupportedDatabase};
use sqlx::executor::Executor;
use std::time::{Duration, SystemTime};

const MODIFIED: &str = "Wed, 01 Jan 2020 00:00:00 GMT";

async fn check_revalidation(state: Data<AppState>) {
    for (since, status) in [
        (None, StatusCode::OK),
        (Some(MODIFIED), StatusCode::NOT_MODIFIED),
        (Some("Tue, 31 Dec 2019 23:59:59 GMT"), StatusCode::OK),
        (
            Some("Wed, 01 Jan 2020 00:00:01 GMT"),
            StatusCode::NOT_MODIFIED,
        ),
    ] {
        let mut request = request_for("/revalidate.txt");
        if let Some(date) = since {
            request = request.insert_header((header::IF_MODIFIED_SINCE, date));
        }
        let response = send_request(request, state.clone()).await.unwrap();
        assert_eq!(response.status(), status, "If-Modified-Since {since:?}");
        if status == StatusCode::OK {
            assert_eq!(
                response.headers().get(header::LAST_MODIFIED).unwrap(),
                MODIFIED
            );
        }
        let expected = if status == StatusCode::OK {
            "asset"
        } else {
            ""
        };
        assert_eq!(crate::common::read_body_string(response).await, expected);
    }
}

#[actix_web::test]
async fn local_file_revalidation() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("revalidate.txt");
    std::fs::write(&path, "asset").unwrap();
    // Filesystems can store fractions of a second, HTTP dates cannot.
    let modified = SystemTime::UNIX_EPOCH + Duration::from_millis(1_577_836_800_500);
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(modified)
        .unwrap();

    let mut config = test_config();
    config.web_root = root.path().into();
    check_revalidation(make_app_data_from_config(config).await.unwrap()).await;
}

#[actix_web::test]
async fn database_file_revalidation() {
    let mut config = test_config();
    if config.database_url.contains("memory") {
        config.database_url = "sqlite://file:test_db_revalidation?mode=memory&cache=shared".into();
    }
    let state = AppState::init(&config).await.unwrap();
    if state.db.info.database_type == SupportedDatabase::Oracle {
        return;
    }
    super::store_file_in_db(&state, "revalidate.txt", b"asset").await;
    let conn = &state.db.connection;
    conn.execute(
        "UPDATE sqlpage_files SET last_modified = '2020-01-01 00:00:00' WHERE path = 'revalidate.txt'",
    )
    .await
    .unwrap();
    let data = make_app_data_from_config(config).await.unwrap();
    check_revalidation(data.clone()).await;

    if state.db.info.database_type == SupportedDatabase::Sqlite {
        conn.execute("UPDATE sqlpage_files SET last_modified = NULL WHERE path = 'revalidate.txt'")
            .await
            .unwrap();
        let request =
            request_for("/revalidate.txt").insert_header((header::IF_MODIFIED_SINCE, MODIFIED));
        let response = send_request(request, data).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(!response.headers().contains_key(header::LAST_MODIFIED));
        assert_eq!(crate::common::read_body_string(response).await, "asset");
    }
}
