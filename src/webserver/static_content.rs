use crate::utils::static_filename;
use actix_web::{
    HttpRequest, HttpResponse, Resource,
    http::header::{
        CacheControl, CacheDirective, ContentEncoding, ETag, EntityTag, Header, IfNoneMatch,
    },
    web,
};

pub(super) fn is_builtin_asset_path(path: &str) -> bool {
    [
        static_filename!("sqlpage.js"),
        static_filename!("error-report.js"),
        static_filename!("apexcharts.js"),
        static_filename!("tomselect.js"),
        static_filename!("sqlpage.css"),
        static_filename!("favicon.svg"),
    ]
    .contains(&path)
}

macro_rules! static_file_endpoint {
    ($filestem:literal, $extension:literal, $mime:literal) => {{
        const FILENAME_WITH_TAG: &str = static_filename!(concat!($filestem, ".", $extension));
        web::resource(FILENAME_WITH_TAG).to(|req: HttpRequest| async move {
            let file_etag = EntityTag::new_strong(FILENAME_WITH_TAG.to_string());
            if matches!(IfNoneMatch::parse(&req), Ok(IfNoneMatch::Items(etags)) if etags.iter().any(|etag| etag.weak_eq(&file_etag))) {
                return HttpResponse::NotModified().finish();
            }
            HttpResponse::Ok()
                .content_type(concat!($mime, ";charset=UTF-8"))
                .insert_header(CacheControl(vec![
                    CacheDirective::Public,
                    CacheDirective::MaxAge(3600 * 24 * 7),
                    CacheDirective::Extension("immutable".to_owned(), None),
                ]))
                .insert_header(ETag(file_etag))
                .insert_header(ContentEncoding::Gzip)
                .body(
                    &include_bytes!(concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/frontend/dist/",
                        $filestem,
                        ".",
                        $extension,
                        ".gz"
                    ))[..],
                )
        })
    }};
}

#[must_use]
pub(super) fn js() -> Resource {
    static_file_endpoint!("sqlpage", "js", "application/javascript")
}

#[must_use]
pub(super) fn error_report_js() -> Resource {
    static_file_endpoint!("error-report", "js", "application/javascript")
}

#[must_use]
pub(super) fn apexcharts_js() -> Resource {
    static_file_endpoint!("apexcharts", "js", "application/javascript")
}

#[must_use]
pub(super) fn tomselect_js() -> Resource {
    static_file_endpoint!("tomselect", "js", "application/javascript")
}

#[must_use]
pub(super) fn css() -> Resource {
    static_file_endpoint!("sqlpage", "css", "text/css")
}

#[must_use]
pub(super) fn favicon() -> Resource {
    static_file_endpoint!("favicon", "svg", "image/svg+xml")
}
