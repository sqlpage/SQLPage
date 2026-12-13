use actix_web::http::StatusCode;

use crate::common::{make_app_data_from_config, response_with, response_with_data, test_config};
mod basic_auth;
mod invalid_header;

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn syntax_error_precedes_redirect() {
    let resp = crate::common::response_for("/tests/errors/syntax_error.sql").await;
    let body = crate::common::read_body_string(resp).await;
    assert!(body.contains("found: ) at Line: 2, Column: 13"), "{body}");
    assert!(body.contains("Statement starts on line 2"), "{body}");
    assert!(!body.contains("⬆️"), "{body}");
    assert!(body.contains("syntax_error.sql"), "{body}");
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn command_start_failure_shows_the_command_and_the_native_cause() {
    let mut config = test_config();
    config.allow_exec = true;
    let response = response_with(
        "/tests/end-to-end/fixtures/error-report/function-exec.sql",
        config,
    )
    .await
    .unwrap();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body = crate::common::read_body_string(response).await;
    let report = crate::common::copied_error_report(&body).unwrap();
    assert!(
        report.starts_with(
            "Missing executable or interpreter for \"./sqlpage-diagnostic-command-that-does-not-exist\"\n"
        ),
        "{report}"
    );
    assert!(report.contains("Line 3, column 13"), "{report}");
    assert!(report.contains(" (os error "), "{report}");
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn null_json_object_keys_point_to_the_key_expression() {
    let app = crate::common::make_app_data().await;
    for path in [
        "/tests/errors/json_object_null_key.sql",
        "/tests/errors/json_object_null_row_key.sql",
    ] {
        let response = response_with_data(path, app.clone()).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = crate::common::read_body_string(response).await;
        let report = crate::common::copied_error_report(&body).unwrap();
        assert!(
            report.starts_with("JSON object keys cannot be NULL\n"),
            "{report}"
        );
        assert!(report.contains("Line 2, column 5"), "{report}");
    }
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn production_html_reports_only_a_support_reference() {
    let mut config = test_config();
    config.environment = sqlpage::app_config::DevOrProd::Production;
    let app = make_app_data_from_config(config).await.unwrap();
    for (path, status, title) in [
        (
            "/tests/errors/syntax_error.sql",
            StatusCode::INTERNAL_SERVER_ERROR,
            "This page couldn’t be displayed",
        ),
        (
            "/tests/data_formats/text_error_leak.sql",
            StatusCode::OK,
            "The rest of this page couldn’t be displayed",
        ),
    ] {
        let response =
            response_with_data(&format!("{path}?private=unique_request_value"), app.clone())
                .await
                .unwrap();
        assert_eq!(response.status(), status);
        let body = crate::common::read_body_string(response).await;
        assert!(
            body.contains(title) && body.contains("Support reference"),
            "{body}"
        );
        for secret in [
            "unique_request_value",
            path,
            "definitely_missing_table_xyz",
            "Copy report",
        ] {
            assert!(!body.contains(secret), "{body}");
        }
    }
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn development_report_redacts_credentials_and_keeps_request_details() {
    let request = crate::common::request_for("/tests/errors/syntax_error.sql?filter=active")
        .method(actix_web::http::Method::POST)
        .insert_header(("Cookie", "session=private-cookie-value"))
        .insert_header(("Authorization", "Bearer private-bearer-value"))
        .insert_header(("Proxy-Authorization", "Basic private-proxy-value"))
        .append_header(("X-Example", "first"))
        .append_header(("X-Example", "second"))
        .set_form([("department", "example-team"), ("encoded", "A B")]);
    let response = crate::common::send_request(request, crate::common::make_app_data().await)
        .await
        .unwrap();
    let body = crate::common::read_body_string(response).await;
    let copy = crate::common::copied_error_report(&body).unwrap();
    assert!(copy.contains("example-team") && copy.contains("filter=active"));
    assert!(copy.contains("x-example: first") && copy.contains("x-example: second"));
    for (header, value) in [
        ("cookie", "private-cookie-value"),
        ("authorization", "private-bearer-value"),
        ("proxy-authorization", "private-proxy-value"),
    ] {
        assert!(
            copy.lines()
                .any(|line| line == format!("{header}: [redacted]"))
        );
        assert!(!body.contains(value) && !copy.contains(value));
    }
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn early_production_error_discards_page_headers() {
    let mut config = test_config();
    config.environment = sqlpage::app_config::DevOrProd::Production;
    let response = response_with("/tests/errors/error_after_headers.sql", config)
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "text/html; charset=utf-8"
    );
    assert!(!response.headers().contains_key("content-disposition"));
    assert!(!response.headers().contains_key("content-length"));
    let body = crate::common::read_body_string(response).await;
    assert!(body.contains("Support reference"), "{body}");
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn early_machine_errors_use_the_negotiated_media_type() {
    let mut config = test_config();
    config.environment = sqlpage::app_config::DevOrProd::Production;
    let app = make_app_data_from_config(config).await.unwrap();
    for content_type in ["application/json", "application/x-ndjson"] {
        let request = crate::common::request_for("/tests/errors/syntax_error.sql")
            .insert_header(("Accept", content_type));
        let response = crate::common::send_request(request, app.clone())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            content_type
        );
        let body = crate::common::read_body_string(response).await;
        let value: serde_json::Value = serde_json::from_str(&body).unwrap();
        let error = if content_type == "application/json" {
            &value[0]["error"]
        } else {
            &value["error"]
        };
        assert!(
            error
                .as_str()
                .unwrap()
                .contains("contact the administrator"),
            "{body}"
        );
    }
}

/// Regression test for a cache privilege-escalation bug.
///
/// `sqlpage.run_sql(...)` loads include files with privilege, so it is allowed to
/// load reserved files under the `sqlpage/` prefix and stores their parsed form in
/// the shared `sql_file_cache`. A subsequent *direct* unprivileged HTTP request for
/// that same reserved path must still be rejected with 403, even while the cache
/// entry is fresh. Before the fix, the fresh cache hit short-circuited the
/// unprivileged path guard and the private SQL was executed and served.
#[actix_web::rt::test(system = "crate::test_database::System")]
async fn test_private_path_not_accessible_after_privileged_cache_priming() {
    // Keep cache entries "fresh" so the bug (skipping the path guard on fresh hits) is exercised.
    let mut config = test_config();
    config.cache_stale_duration_ms = Some(60_000);
    let app_data = make_app_data_from_config(config).await.unwrap();

    // 1. A trusted page primes the cache by loading the reserved file with privilege.
    let prime = response_with_data("/tests/errors/prime_private_cache.sql", app_data.clone())
        .await
        .expect("priming page should render");
    assert_eq!(prime.status(), StatusCode::OK);
    let prime_body = crate::common::read_body_string(prime).await;
    assert!(
        prime_body.contains("private cache bypass secret"),
        "priming page should have executed the private file via run_sql, got: {prime_body}"
    );

    // 2. A direct unprivileged HTTP request for the reserved path must stay forbidden.
    for path in [
        "/sqlpage/private_cache_bypass_test.sql",
        // Extensionless alias: routing appends .sql and finds the fresh cache entry.
        "/sqlpage/private_cache_bypass_test",
    ] {
        let status = response_with_data(path, app_data.clone())
            .await
            .unwrap_err()
            .as_response_error()
            .status_code();
        assert_eq!(
            status,
            StatusCode::FORBIDDEN,
            "{path} must be forbidden even after privileged cache priming, got {status}"
        );
    }
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn test_privileged_paths_are_not_accessible() {
    let resp_result = response_with("/sqlpage/migrations/0001_init.sql", test_config()).await;
    assert!(
        resp_result.is_err(),
        "Accessing a migration file should be forbidden, but received success: {resp_result:?}"
    );
    let resp = resp_result.unwrap_err().error_response();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    let body = actix_web::body::to_bytes(resp.into_body()).await.unwrap();
    assert!(
        String::from_utf8_lossy(&body)
            .to_lowercase()
            .contains("forbidden"),
    );
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn test_404_fallback() {
    let app_data = crate::common::make_app_data().await;
    for f in [
        "/tests/errors/does_not_exist.sql",
        "/tests/errors/does_not_exist.html",
        "/tests/errors/does_not_exist/",
    ] {
        let resp = response_with_data(f, app_data.clone()).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "{f} isnt 200");
        let body = crate::common::read_body_string(resp).await;
        assert!(body.starts_with("<!DOCTYPE html>"));
        for marker in ["But the ", "404.sql", "file saved the day!"] {
            assert!(body.contains(marker), "{f} should contain {marker:?}");
        }
        assert!(!body.contains("error"), "{f} should not contain an error");
    }
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn test_default_404() {
    let app_data = crate::common::make_app_data().await;
    let msg = "The page you were looking for does not exist";
    for f in [
        "/i-do-not-exist.html",
        "/i-do-not-exist.sql",
        "/i-do-not-exist/",
        "/i-do-not-exist",
        "/tests/it_works.txt/site/wp-includes/wlwmanifest.xml",
    ] {
        let resp = response_with_data(f, app_data.clone()).await.unwrap();
        assert_eq!(
            resp.status(),
            StatusCode::NOT_FOUND,
            "{f} should return 404"
        );
        let body = crate::common::read_body_string(resp).await;
        assert!(body.starts_with("<!DOCTYPE html>"), "{f} is not HTML");
        assert!(body.contains(msg), "{f} should contain {msg:?}");
        assert!(!body.contains("error"), "{f} should not contain an error");
    }
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn test_requesting_a_directory_is_not_found() {
    let resp_result = response_with("/tests/errors/is_a_directory.d", test_config()).await;
    let status = match resp_result {
        Ok(resp) => resp.status(),
        Err(e) => e.as_response_error().status_code(),
    };
    assert_eq!(status, StatusCode::NOT_FOUND);
}
