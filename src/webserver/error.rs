//! HTTP error responses. Machine formats use the environment-filtered message.
//! HTML reports add source and request data only in development.

mod report;
use super::database::diagnostic::SqlSource;
use super::http::{RequestContext, ResponseFormat};
use std::path::PathBuf;

use crate::AppState;
use crate::app_config::DevOrProd;
use crate::webserver::ErrorWithStatus;
use actix_web::HttpResponseBuilder;
use actix_web::error::UrlencodedError;
use actix_web::http::{StatusCode, header};
use actix_web::{HttpRequest, HttpResponse};
use handlebars::{Renderable, StringOutput};
use serde_json::{Value, json};

/// Generic message shown to end users in production instead of the detailed
/// error, which would leak the source file path, the SQL statement, and the
/// raw database error text.
const PRODUCTION_ERROR_MESSAGE: &str =
    "Please contact the administrator for more information. The error has been logged.";

const DEV_ERROR_NOTE: &str = "You can hide error messages like this one from your users by setting the 'environment' configuration option to 'production'.";

/// The client-safe message plus the fields supported by existing custom error templates.
#[derive(Debug, Clone)]
pub struct ClientError {
    /// One-line, client-safe message. Generic in production, detailed in
    /// development. Suitable for machine formats (JSON/NDJSON/SSE/CSV).
    message: String,
    /// Causes chain, for the human-facing HTML backtrace. Empty in production.
    backtrace: Vec<String>,
    /// The query that failed, shown to humans in development. `None` in
    /// production and when not applicable.
    query_number: Option<usize>,
    /// Hint shown to humans in development on how to hide errors. `None` in
    /// production.
    note: Option<&'static str>,
    /// `true` when this error was reduced to the generic production message.
    /// This is the only environment-derived flag callers may branch on, so the
    /// environment itself is never consulted outside [`ClientError::new`].
    is_generic: bool,
}

impl ClientError {
    /// Reduces a raw error to the client-safe form for the given environment.
    /// In production, only the generic message survives; in development, the
    /// full detail (message, backtrace, hint) is kept.
    ///
    /// This is the single location in the whole codebase that consults the
    /// environment (the only call to `DevOrProd::is_prod`) to decide how much
    /// of an error reaches a client. Renderers never make this decision; they
    /// only forward the configured environment here and then format the result.
    #[must_use]
    pub fn new(error: &anyhow::Error, environment: DevOrProd, query_number: Option<usize>) -> Self {
        if environment.is_prod() {
            Self {
                message: PRODUCTION_ERROR_MESSAGE.to_owned(),
                backtrace: Vec::new(),
                query_number: None,
                note: None,
                is_generic: true,
            }
        } else {
            Self {
                message: if SqlSource::is_attached_to(error) {
                    format!("{error:#}")
                } else {
                    error.to_string()
                },
                backtrace: get_backtrace_as_strings(error),
                query_number,
                note: Some(DEV_ERROR_NOTE),
                is_generic: false,
            }
        }
    }

    /// The single-line, client-safe message used by machine-readable formats
    /// (JSON, NDJSON, SSE) and CSV.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Whether this error was reduced to the generic production message.
    #[must_use]
    pub fn is_generic(&self) -> bool {
        self.is_generic
    }

    /// The data passed to the `error` HTML component. Every field is already
    /// client-safe (empty/`None` in production).
    #[must_use]
    pub fn to_html_data(&self) -> Value {
        json!({
            "query_number": self.query_number,
            "description": self.message,
            "backtrace": self.backtrace,
            "note": self.note,
        })
    }
}

/// Enrich only the HTML representation. All developer data stays behind the
/// same disclosure check as the machine-readable response.
pub(crate) fn html_data(
    error: &anyhow::Error,
    state: &AppState,
    context: Option<&RequestContext>,
    number: Option<usize>,
    partial: bool,
) -> Value {
    let client = ClientError::new(error, state.config.environment, number);
    let mut data = client.to_html_data();
    if client.is_generic() {
        let reference = context.and_then(|ctx| ctx.reference).map_or_else(
            || format!("{:016x}", rand::random::<u64>()),
            |id| id.to_string(),
        );
        log::error!("Support reference {reference}: {error:#}");
        data["reference"] = json!(reference);
        data["partial"] = json!(partial);
    } else {
        log::error!("{error:#}");
        data["report"] = json!(report::Report::new(error, &state.db.info, context));
        data["embedded"] = json!(context.is_some_and(|ctx| ctx.is_embedded));
        data["details_id"] = json!(format!("sqlpage-error-{:016x}", rand::random::<u64>()));
    }
    data
}

/// Collects the chain of error causes as strings, for the human-facing HTML
/// backtrace shown in development.
#[must_use]
pub(crate) fn get_backtrace_as_strings(error: &anyhow::Error) -> Vec<String> {
    let mut backtrace = vec![];
    let mut source = error.source();
    while let Some(s) = source {
        backtrace.push(format!("{s}"));
        source = s.source();
    }
    backtrace
}

fn error_to_html_string(app_state: &AppState, data: Value) -> anyhow::Result<String> {
    let mut out = StringOutput::new();
    let shell_template = app_state
        .all_templates
        .get_sourced_static_template("shell")?;
    let error_template = app_state
        .all_templates
        .get_sourced_static_template("error")?;
    let registry = &app_state.all_templates.handlebars;
    let shell_ctx = handlebars::Context::null();
    // Reduce the error to its client-safe form before rendering. In production
    // this hides the message, backtrace, and source detail behind the generic
    // text shown by the `error` template.
    let err_ctx = handlebars::Context::wraps(data)?;
    let rc = &mut handlebars::RenderContext::new(None);

    // Open the shell component
    shell_template
        .parts
        .before_list
        .render(registry, &shell_ctx, rc, &mut out)
        .map_err(|error| shell_template.render_error(error))?;

    // Open the error component
    error_template
        .parts
        .before_list
        .render(registry, &err_ctx, rc, &mut out)
        .map_err(|error| error_template.render_error(error))?;
    // Close the error component
    error_template
        .parts
        .after_list
        .render(registry, &err_ctx, rc, &mut out)
        .map_err(|error| error_template.render_error(error))?;

    // Close the shell component
    shell_template
        .parts
        .after_list
        .render(registry, &shell_ctx, rc, &mut out)
        .map_err(|error| shell_template.render_error(error))?;

    Ok(out.into_string()?)
}

pub(super) fn anyhow_err_to_actix_resp(e: &anyhow::Error, state: &AppState) -> HttpResponse {
    error_response(e, state, None)
}

fn error_response(
    e: &anyhow::Error,
    state: &AppState,
    context: Option<&RequestContext>,
) -> HttpResponse {
    let mut resp = HttpResponseBuilder::new(StatusCode::INTERNAL_SERVER_ERROR);
    resp.insert_header((header::CACHE_CONTROL, "no-store"));

    if let Some(status) = anyhow_error_status(e) {
        resp.status(status);
        if status == StatusCode::UNAUTHORIZED {
            resp.append_header((
                header::WWW_AUTHENTICATE,
                "Basic realm=\"Authentication required\", charset=\"UTF-8\"",
            ));
        }
    }
    if is_pool_timeout(e) {
        use rand::RngExt;
        resp.insert_header((
            header::RETRY_AFTER,
            header::HeaderValue::from(rand::rng().random_range(1..=15)),
        ));
    }
    if let Some(ctx) = context
        && ctx.response_format != ResponseFormat::Html
    {
        log::error!("{e:#}");
        let client = ClientError::new(e, state.config.environment, None);
        let row = json!({"error": client.message()});
        resp.content_type(ctx.response_format.content_type());
        return match ctx.response_format {
            ResponseFormat::Json => resp.json([row]),
            _ => resp.body(format!("{row}\n")),
        };
    }
    let data = html_data(e, state, context, None, false);
    let fallback = data["reference"].as_str().map_or_else(
        || data["description"].as_str().unwrap_or_default().to_owned(),
        |reference| format!("This page couldn’t be displayed. Support reference: {reference}"),
    );
    match error_to_html_string(state, data) {
        Ok(body) => {
            resp.insert_header((header::CONTENT_TYPE, header::ContentType::html()));
            resp.body(body)
        }
        Err(second_err) => {
            log::error!("Unable to render error page: {second_err:#}");
            resp.content_type(header::ContentType::plaintext())
                .body(fallback)
        }
    }
}

pub(crate) fn anyhow_error_status(e: &anyhow::Error) -> Option<StatusCode> {
    e.chain()
        .find_map(|cause| {
            cause
                .downcast_ref::<ErrorWithStatus>()
                .map(|error| error.status)
        })
        .or_else(|| is_pool_timeout(e).then_some(StatusCode::TOO_MANY_REQUESTS))
}

fn is_pool_timeout(e: &anyhow::Error) -> bool {
    e.chain().any(|cause| {
        matches!(
            cause.downcast_ref::<sqlx::error::Error>(),
            Some(sqlx::error::Error::PoolTimedOut)
        )
    })
}

pub(super) fn send_anyhow_error(
    e: &anyhow::Error,
    resp_send: tokio::sync::oneshot::Sender<HttpResponse>,
    state: &AppState,
    context: &RequestContext,
) {
    resp_send
        .send(error_response(e, state, Some(context)))
        .unwrap_or_else(|_| log::error!("could not send headers"));
}

pub(super) fn anyhow_err_to_actix(e: anyhow::Error, state: &AppState) -> actix_web::Error {
    let resp = anyhow_err_to_actix_resp(&e, state);
    actix_web::error::InternalError::from_response(e, resp).into()
}

pub(super) fn handle_form_error(
    decode_err: UrlencodedError,
    _req: &HttpRequest,
) -> actix_web::Error {
    match decode_err {
        UrlencodedError::Overflow { size, limit } => {
            actix_web::error::ErrorPayloadTooLarge(format!(
                "The submitted form data size ({size} bytes) exceeds the maximum allowed upload size ({limit} bytes). \
                    You can increase this limit by setting max_uploaded_file_size in the configuration file.",
            ))
        }
        _ => actix_web::Error::from(decode_err),
    }
}

pub(super) fn bind_error(e: std::io::Error, listen_on: std::net::SocketAddr) -> anyhow::Error {
    let (ip, port) = (listen_on.ip(), listen_on.port());
    // Let's try to give a more helpful error message in common cases
    let ctx = match e.kind() {
        std::io::ErrorKind::AddrInUse => format!(
            "Another program is already using port {port} (maybe {} ?). \
            You can either stop that program or change the port in the configuration file.",
            if port == 80 || port == 443 {
                "Apache or Nginx"
            } else {
                "another instance of SQLPage"
            },
        ),
        std::io::ErrorKind::PermissionDenied => format!(
            "You do not have permission to bind to {ip} on port {port}. \
            You can either run SQLPage as root with sudo, give it the permission to bind to low ports with `sudo setcap cap_net_bind_service=+ep {executable_path}`, \
            or change the port in the configuration file.",
            executable_path = std::env::current_exe()
                .unwrap_or_else(|_| PathBuf::from("sqlpage.bin"))
                .display(),
        ),
        std::io::ErrorKind::AddrNotAvailable => format!(
            "The IP address {ip} does not exist on this computer. \
            You can change the value of listen_on in the configuration file.",
        ),
        _ => format!("Unable to bind to {ip} on port {port}"),
    };
    anyhow::anyhow!(e).context(ctx)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Structural guard for the production-leak invariant.
    ///
    /// Every output format renders an error solely from the fields of
    /// [`ClientError`] (via [`ClientError::message`] for machine formats and
    /// [`ClientError::to_html_data`] for HTML). If, in production, neither of
    /// those exposes any sensitive substring of the original error, then no
    /// renderer can leak, including formats added in the future. This test
    /// asserts exactly that at the single boundary, so it does not need to be
    /// repeated per format.
    #[test]
    fn test_production_client_error_hides_all_detail() {
        let sensitive = anyhow::anyhow!("DB error near 'secret_table'")
            .context("The SQL statement sent by SQLPage was: SELECT * FROM secret_table")
            .context("Error in file /srv/www/private/admin.sql");

        let client_error = ClientError::new(&sensitive, DevOrProd::Production, Some(3));

        // Everything a renderer can read about the error, serialized together.
        let exposed = format!(
            "{}\n{}",
            client_error.message(),
            client_error.to_html_data()
        );

        for needle in [
            "secret_table",
            "SELECT",
            "/srv/www/private/admin.sql",
            ".sql",
            "DB error",
        ] {
            assert!(
                !exposed.contains(needle),
                "production ClientError leaked {needle:?}: {exposed}"
            );
        }
        assert!(
            exposed.to_lowercase().contains("administrator"),
            "production ClientError should carry the generic message: {exposed}"
        );
        // The query number is detail too: it must not survive into production.
        assert!(
            !exposed.contains('3'),
            "production ClientError leaked the query number: {exposed}"
        );
        assert!(
            client_error.is_generic(),
            "a production ClientError must report itself as generic"
        );
    }

    /// In development, the full detail must be preserved so authors can debug.
    #[test]
    fn test_development_client_error_keeps_detail() {
        let error = anyhow::anyhow!("near 'secret_table': syntax error")
            .context("The SQL statement sent by SQLPage was: SELECT 1");
        let client_error = ClientError::new(&error, DevOrProd::Development, Some(2));
        assert!(client_error.message().contains("SELECT 1"));
        assert!(!client_error.is_generic());
        let html = client_error.to_html_data();
        assert_eq!(html["query_number"], json!(2));
        assert!(html["backtrace"].as_array().is_some_and(|b| !b.is_empty()));
        assert!(html["note"].is_string());
    }
}
