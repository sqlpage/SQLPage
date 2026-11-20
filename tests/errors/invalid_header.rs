use crate::common::response_for;
use actix_web::http::StatusCode;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde_json::{Value, json};

struct InvalidHeaderCase {
    name: &'static str,
    properties: Value,
}

async fn assert_invalid_header_response(case: &InvalidHeaderCase) {
    let properties = serde_json::to_string(&case.properties).unwrap();
    let properties = utf8_percent_encode(&properties, NON_ALPHANUMERIC).to_string();
    let path = format!("/tests/errors/invalid_header.sql?properties={properties}");

    let resp = response_for(&path).await;

    assert_eq!(
        resp.status(),
        StatusCode::INTERNAL_SERVER_ERROR,
        "{} should return a 500 response",
        case.name
    );

    let body_str = crate::common::read_body_string(resp).await;
    assert!(
        body_str.to_lowercase().contains("error"),
        "{} should render an error response body, got:\n{body_str}",
        case.name
    );
    let report = crate::common::copied_error_report(&body_str).expect("development report");
    assert!(report.contains("invalid_header.sql (Line 1)"), "{report}");
    assert!(report.contains("select 'dynamic' as component"), "{report}");
}

#[actix_web::rt::test(system = "crate::test_database::System")]
async fn test_invalid_header_components_return_an_error_response() {
    let cases = vec![
        InvalidHeaderCase {
            name: "cookie domain with newline",
            properties: json!({
                "component": "cookie",
                "name": "boom",
                "value": "x",
                "domain": "\n",
            }),
        },
        InvalidHeaderCase {
            name: "cookie path with DEL",
            properties: json!({
                "component": "cookie",
                "name": "boom",
                "value": "x",
                "path": "\u{007f}",
            }),
        },
        InvalidHeaderCase {
            name: "http_header value with carriage return",
            properties: json!({
                "component": "http_header",
                "X-Test": "\r",
            }),
        },
        InvalidHeaderCase {
            name: "redirect link with NUL",
            properties: json!({
                "component": "redirect",
                "link": "\u{0000}",
            }),
        },
        InvalidHeaderCase {
            name: "authentication link with unit separator",
            properties: json!({
                "component": "authentication",
                "link": "\u{001f}",
            }),
        },
        InvalidHeaderCase {
            name: "download filename with newline",
            properties: json!({
                "component": "download",
                "data_url": "data:text/plain,ok",
                "filename": "\n",
            }),
        },
        InvalidHeaderCase {
            name: "csv filename with carriage return",
            properties: json!({
                "component": "csv",
                "filename": "\r",
            }),
        },
        InvalidHeaderCase {
            name: "csv title with NUL",
            properties: json!({
                "component": "csv",
                "title": "\u{0000}",
            }),
        },
    ];

    for case in &cases {
        assert_invalid_header_response(case).await;
    }
}
