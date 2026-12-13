//! Handles the rendering of SQL query results into HTTP responses using components.
//!
//! This module is responsible for transforming database query results into formatted HTTP responses
//! by utilizing a component-based rendering system. It supports multiple output formats including HTML,
//! JSON, and CSV.
//!
//! # Components
//!
//! Components are small user interface elements that display data in specific ways. The rendering
//! system supports two types of parameters for components:
//!
//! * **Top-level parameters**: Properties that customize the component's appearance and behavior
//! * **Row-level parameters**: The actual data to be displayed within the component
//!
//! # Page Context States
//!
//! The rendering process moves through different states represented by [`PageContext`]:
//!
//! * `Header`: Initial state for processing HTTP headers and response setup
//! * `Body`: Active rendering state where component output is generated
//! * `Close`: Final state indicating the response is complete
//!
//! # Header Components
//!
//! Some components must be processed before any response body is sent:
//!
//! * [`status_code`](https://sql-page.com/component.sql?component=status_code): Sets the HTTP response status
//! * [`http_header`](https://sql-page.com/component.sql?component=http_header): Sets custom HTTP headers
//! * [`redirect`](https://sql-page.com/component.sql?component=redirect): Performs HTTP redirects
//! * `authentication`: Handles password-protected access
//! * `cookie`: Manages browser cookies
//!
//! # Body Components
//!
//! The module supports multiple output formats through different renderers:
//!
//! * HTML: Renders templated HTML output using components
//! * JSON: Generates JSON responses for API endpoints
//! * CSV: Creates downloadable CSV files
//!
//! For more details on available components and their usage, see the
//! [SQLPage documentation](https://sql-page.com/documentation.sql).

use crate::AppState;
use crate::diagnostic::Diagnostic;
use crate::templates::SourcedTemplate;
use crate::webserver::ErrorWithStatus;
use crate::webserver::database::{SqlFile, diagnostic::SqlSource, sql::SourceSpan};
use crate::webserver::error::{ClientError, anyhow_error_status, html_data};
use crate::webserver::http::{RequestContext, ResponseFormat};
use crate::webserver::response_writer::{AsyncResponseWriter, ResponseWriter};
use actix_web::body::MessageBody;
use actix_web::cookie::time::OffsetDateTime;
use actix_web::cookie::time::format_description::well_known::Rfc3339;
use actix_web::http::header::{
    ContentDisposition, DispositionParam, DispositionType, TryIntoHeaderPair,
};
use actix_web::http::{StatusCode, header};
use actix_web::{HttpResponse, HttpResponseBuilder};
use anyhow::{Context as AnyhowContext, bail};
use awc::cookie::time::Duration;
use handlebars::{BlockContext, JsonValue, Renderable};
use serde_json::{Value, json};
use std::borrow::Cow;
use std::convert::TryFrom;
use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;

pub enum PageContext {
    /// Indicates that we should stay in the header context
    Header(HeaderContext),

    /// Indicates that we should start rendering the body
    Body {
        http_response: HttpResponseBuilder,
        renderer: AnyRenderBodyContext,
    },

    /// The response is ready, and should be sent as is. No further statements should be executed
    Close(HttpResponse),
}

/// Handles the first SQL statements, before the headers have been sent to
pub struct HeaderContext {
    app_state: Arc<AppState>,
    pub request_context: RequestContext,
    pub writer: ResponseWriter,
    response: HttpResponseBuilder,
    has_status: bool,
}

impl HeaderContext {
    #[must_use]
    pub fn new(
        app_state: Arc<AppState>,
        request_context: RequestContext,
        writer: ResponseWriter,
    ) -> Self {
        let mut response = HttpResponseBuilder::new(StatusCode::OK);
        response.content_type(request_context.response_format.content_type());
        if request_context.response_format == ResponseFormat::Html {
            let tpl = &app_state.config.content_security_policy;
            request_context
                .content_security_policy
                .apply_to_response(tpl, &mut response);
        }
        Self {
            app_state,
            request_context,
            writer,
            response,
            has_status: false,
        }
    }
    pub async fn handle_row(self, data: JsonValue) -> anyhow::Result<PageContext> {
        self.handle_row_with_source(data, None).await
    }

    pub(crate) async fn handle_row_with_source(
        self,
        data: JsonValue,
        span: Option<SourceSpan>,
    ) -> anyhow::Result<PageContext> {
        log::debug!("Handling header row: {data}");
        let Some(component) =
            get_object_str(&data, "component").and_then(|s| HeaderComponent::try_from(s).ok())
        else {
            return self.start_body(data, span).await;
        };
        let file = self.request_context.sql_file.clone();
        let result = match component {
            HeaderComponent::StatusCode => self.status_code(&data).map(PageContext::Header),
            HeaderComponent::HttpHeader => self.add_http_header(&data).map(PageContext::Header),
            HeaderComponent::Redirect => self.redirect(&data),
            HeaderComponent::Json => self.json(&data),
            HeaderComponent::Csv => self.csv(&data).await,
            HeaderComponent::Cookie => self.add_cookie(&data).map(PageContext::Header),
            HeaderComponent::Authentication => self.authentication(data).await,
            HeaderComponent::Download => self.download(&data),
            HeaderComponent::Log => self.log(&data),
        };
        at_statement(result, &file, span)
    }

    pub async fn handle_error(self, err: anyhow::Error) -> anyhow::Result<PageContext> {
        if self.request_context.response_format != ResponseFormat::Html
            || anyhow_error_status(&err).is_some()
        {
            return Err(err);
        }
        // The page hasn't sent its headers. Its length, media type, cookies and
        // other headers belong to the successful response, not the error page.
        let mut error_page = Self::new(self.app_state, self.request_context, self.writer);
        error_page
            .response
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .insert_header((header::CACHE_CONTROL, "no-store"));
        let mut data = html_data(
            &err,
            &error_page.app_state,
            Some(&error_page.request_context),
            None,
            false,
        );
        data["component"] = json!("error");
        error_page.start_body(data, None).await
    }

    fn status_code(mut self, data: &JsonValue) -> anyhow::Result<Self> {
        let status_code = data
            .as_object()
            .and_then(|m| m.get("status"))
            .with_context(|| "status_code component requires a status")?
            .as_u64()
            .with_context(|| "status must be a number")?;
        let code = u16::try_from(status_code)
            .with_context(|| format!("status must be a number between 0 and {}", u16::MAX))?;
        self.response.status(StatusCode::from_u16(code)?);
        self.has_status = true;
        Ok(self)
    }

    fn insert_header(&mut self, header: impl TryIntoHeaderPair) -> anyhow::Result<()> {
        let pair = header.try_into_pair().map_err(Into::into)?;
        self.response.insert_header(pair);
        Ok(())
    }

    fn append_header(&mut self, header: impl TryIntoHeaderPair) -> anyhow::Result<()> {
        let pair = header.try_into_pair().map_err(Into::into)?;
        self.response.append_header(pair);
        Ok(())
    }

    fn add_http_header(mut self, data: &JsonValue) -> anyhow::Result<Self> {
        let obj = data.as_object().with_context(|| "expected object")?;
        for (name, value) in obj {
            if name == "component" {
                continue;
            }
            let value_str = value
                .as_str()
                .with_context(|| "http header values must be strings")?;
            if name.eq_ignore_ascii_case("location") && !self.has_status {
                self.response.status(StatusCode::FOUND);
                self.has_status = true;
            }
            let header = TryIntoHeaderPair::try_into_pair((name.as_str(), value_str))
                .map_err(|e| anyhow::anyhow!("Invalid header: {name}:{value_str}: {e:#?}"))?;
            self.insert_header(header)?;
        }
        Ok(self)
    }

    fn add_cookie(mut self, data: &JsonValue) -> anyhow::Result<Self> {
        let obj = data.as_object().with_context(|| "expected object")?;
        let name = obj
            .get("name")
            .and_then(JsonValue::as_str)
            .with_context(|| "cookie name must be a string")?;
        let mut cookie = actix_web::cookie::Cookie::named(name);

        let path = obj.get("path").and_then(JsonValue::as_str);
        if let Some(path) = path {
            cookie.set_path(path);
        } else {
            cookie.set_path("/");
        }
        let domain = obj.get("domain").and_then(JsonValue::as_str);
        if let Some(domain) = domain {
            cookie.set_domain(domain);
        }

        let remove = obj.get("remove");
        if remove == Some(&json!(true)) || remove == Some(&json!(1)) {
            cookie.make_removal();
            self.response.cookie(cookie);
            log::trace!("Removing cookie {name}");
            return Ok(self);
        }

        let value = obj
            .get("value")
            .and_then(JsonValue::as_str)
            .with_context(|| "The 'value' property of the cookie component is required (unless 'remove' is set) and must be a string.")?;
        cookie.set_value(value);
        let http_only = obj.get("http_only");
        cookie.set_http_only(http_only != Some(&json!(false)) && http_only != Some(&json!(0)));
        let same_site = obj.get("same_site").and_then(Value::as_str);
        cookie.set_same_site(match same_site {
            Some("none") => actix_web::cookie::SameSite::None,
            Some("lax") => actix_web::cookie::SameSite::Lax,
            None | Some("strict") => actix_web::cookie::SameSite::Strict, // strict by default
            Some(other) => bail!("Cookie: invalid value for same_site: {other}"),
        });
        let secure = obj.get("secure");
        cookie.set_secure(secure != Some(&json!(false)) && secure != Some(&json!(0)));
        if let Some(max_age_json) = obj.get("max_age") {
            let seconds = max_age_json
                .as_i64()
                .ok_or_else(|| anyhow::anyhow!("max_age must be a number, not {max_age_json}"))?;
            cookie.set_max_age(Duration::seconds(seconds));
        }
        let expires = obj.get("expires");
        if let Some(expires) = expires {
            cookie.set_expires(actix_web::cookie::Expiration::DateTime(match expires {
                JsonValue::String(s) => OffsetDateTime::parse(s, &Rfc3339)?,
                JsonValue::Number(n) => OffsetDateTime::from_unix_timestamp(
                    n.as_i64().with_context(|| "expires must be a timestamp")?,
                )?,
                _ => bail!("expires must be a string or a number"),
            }));
        }
        log::trace!("Setting cookie {cookie}");
        self.append_header((header::SET_COOKIE, cookie.encoded().to_string()))?;
        Ok(self)
    }

    fn redirect(mut self, data: &JsonValue) -> anyhow::Result<PageContext> {
        self.response.status(StatusCode::FOUND);
        self.has_status = true;
        let link = get_object_str(data, "link")
            .with_context(|| "The redirect component requires a 'link' property")?;
        self.insert_header((header::LOCATION, link))?;
        self.close_with_body(())
    }

    /// Answers to the HTTP request with a single json object
    fn json(mut self, data: &JsonValue) -> anyhow::Result<PageContext> {
        self.insert_header((header::CONTENT_TYPE, "application/json"))?;
        if let Some(contents) = data.get("contents") {
            let json_response = if let Some(s) = contents.as_str() {
                s.as_bytes().to_owned()
            } else {
                serde_json::to_vec(contents)?
            };
            self.close_with_body(json_response)
        } else {
            let body_type = get_object_str(data, "type");
            let json_renderer = match body_type {
                None | Some("array") => JsonBodyRenderer::new_array(self.writer),
                Some("jsonlines") => JsonBodyRenderer::new_jsonlines(self.writer),
                Some("sse") => {
                    self.insert_header((header::CONTENT_TYPE, "text/event-stream"))?;
                    JsonBodyRenderer::new_server_sent_events(self.writer)
                }
                _ => bail!(
                    "Invalid value for the 'type' property of the json component: {body_type:?}"
                ),
            };
            let renderer = AnyRenderBodyContext::new(
                BodyRenderer::Json(json_renderer),
                self.app_state.config.environment,
            );
            let http_response = self.response;
            Ok(PageContext::Body {
                http_response,
                renderer,
            })
        }
    }

    async fn csv(mut self, options: &JsonValue) -> anyhow::Result<PageContext> {
        self.insert_header((header::CONTENT_TYPE, "text/csv; charset=utf-8"))?;
        if let Some(filename) =
            get_object_str(options, "filename").or_else(|| get_object_str(options, "title"))
        {
            let extension = if filename.contains('.') { "" } else { ".csv" };
            self.insert_header(attachment_with_filename(&format!("{filename}{extension}")))?;
        }
        let environment = self.app_state.config.environment;
        let csv_renderer = CsvBodyRenderer::new(self.writer, options).await?;
        let renderer = AnyRenderBodyContext::new(BodyRenderer::Csv(csv_renderer), environment);
        let http_response = self.response.take();
        Ok(PageContext::Body {
            renderer,
            http_response,
        })
    }

    async fn authentication(mut self, mut data: JsonValue) -> anyhow::Result<PageContext> {
        let password_hash = take_object_str(&mut data, "password_hash");
        let password = take_object_str(&mut data, "password");
        if let (Some(password), Some(password_hash)) = (password, password_hash) {
            log::debug!("Authentication with password_hash = {password_hash:?}");
            match verify_password_async(password_hash, password).await? {
                Ok(()) => return Ok(PageContext::Header(self)),
                Err(e) => log::info!("Password didn't match: {e}"),
            }
        }
        log::debug!("Authentication failed");
        // The authentication failed
        if let Some(link) = get_object_str(&data, "link") {
            self.response.status(StatusCode::FOUND);
            self.has_status = true;
            self.insert_header((header::LOCATION, link))?;
            let response = self.into_response(
                "Sorry, but you are not authorized to access this page. \
                Redirecting to the login page...",
            )?;
            Ok(PageContext::Close(response))
        } else {
            anyhow::bail!(ErrorWithStatus {
                status: StatusCode::UNAUTHORIZED
            })
        }
    }

    fn download(mut self, options: &JsonValue) -> anyhow::Result<PageContext> {
        if let Some(filename) = get_object_str(options, "filename") {
            self.insert_header(attachment_with_filename(filename))?;
        }
        let data_url = get_object_str(options, "data_url")
            .with_context(|| "The download component requires a 'data_url' property")?;
        let (content_type, body_bytes) =
            crate::webserver::database::blob_to_data_url::decode_data_uri(data_url)?;
        if !content_type.is_empty() {
            self.insert_header((header::CONTENT_TYPE, content_type))?;
        }
        self.close_with_body(body_bytes)
    }

    fn log(self, data: &JsonValue) -> anyhow::Result<PageContext> {
        handle_log_component(&self.request_context.source_path, None, data)?;
        Ok(PageContext::Header(self))
    }

    fn add_server_timing_header(&mut self) -> anyhow::Result<()> {
        if let Some(header_value) = self.request_context.server_timing.header_value() {
            self.insert_header(("Server-Timing", header_value))?;
        }
        Ok(())
    }

    fn into_response<B: MessageBody + 'static>(mut self, body: B) -> anyhow::Result<HttpResponse> {
        self.add_server_timing_header()?;
        match self.response.message_body(body) {
            Ok(response) => Ok(response.map_into_boxed_body()),
            Err(e) => Err(anyhow::anyhow!(
                "An error occured while generating the request headers: {e:#}"
            )),
        }
    }

    fn close_with_body<B: MessageBody + 'static>(self, body: B) -> anyhow::Result<PageContext> {
        Ok(PageContext::Close(self.into_response(body)?))
    }

    async fn start_body(
        mut self,
        data: JsonValue,
        span: Option<SourceSpan>,
    ) -> anyhow::Result<PageContext> {
        self.add_server_timing_header()?;
        let environment = self.app_state.config.environment;
        let body_renderer = match self.request_context.response_format {
            ResponseFormat::Json => BodyRenderer::Json(JsonBodyRenderer::new_array_with_first_row(
                self.writer,
                &data,
            )),
            ResponseFormat::JsonLines => BodyRenderer::Json(
                JsonBodyRenderer::new_jsonlines_with_first_row(self.writer, &data),
            ),
            ResponseFormat::Html => {
                let html_renderer = HtmlRenderContext::new_with_source(
                    self.app_state,
                    self.request_context,
                    self.writer,
                    data,
                    span,
                )
                .await?;
                BodyRenderer::Html(html_renderer)
            }
        };
        let renderer = AnyRenderBodyContext::new(body_renderer, environment);
        let http_response = self.response;
        Ok(PageContext::Body {
            renderer,
            http_response,
        })
    }

    pub fn close(self) -> anyhow::Result<HttpResponse> {
        self.into_response(())
    }
}

async fn verify_password_async(
    password_hash: String,
    password: String,
) -> Result<Result<(), argon2::password_hash::Error>, anyhow::Error> {
    tokio::task::spawn_blocking(move || {
        use argon2::password_hash::PasswordVerifier;

        let hash = argon2::password_hash::phc::PasswordHash::new(&password_hash)
            .map_err(|e| anyhow::anyhow!("invalid value for the password_hash property: {e}"))?;
        Ok(argon2::Argon2::default().verify_password(password.as_bytes(), &hash))
    })
    .await?
}

/// Builds an `attachment` `Content-Disposition` header with the given filename,
/// using actix-web's structured [`ContentDisposition`] type so the filename is
/// properly quoted and escaped. This prevents a user-supplied filename
/// containing `;`, `"`, or `=` from injecting additional header parameters
/// (e.g. a second, agent-preferred `filename*`).
fn attachment_with_filename(filename: &str) -> ContentDisposition {
    ContentDisposition {
        disposition: DispositionType::Attachment,
        parameters: vec![DispositionParam::Filename(filename.to_owned())],
    }
}

fn get_object_str<'a>(json: &'a JsonValue, key: &str) -> Option<&'a str> {
    json.as_object()
        .and_then(|obj| obj.get(key))
        .and_then(JsonValue::as_str)
}

fn take_object_str(json: &mut JsonValue, key: &str) -> Option<String> {
    match json.get_mut(key)?.take() {
        JsonValue::String(s) => Some(s),
        _ => None,
    }
}

fn at_statement<T>(
    result: anyhow::Result<T>,
    file: &SqlFile,
    span: Option<SourceSpan>,
) -> anyhow::Result<T> {
    result.map_err(|error| {
        if let Some(span) = span {
            SqlSource::attach(error, file, span.into())
        } else {
            error
        }
    })
}

/// A body renderer for one of the supported output formats. It can receive
/// rows and write them, in its format, to an `io::Write`.
pub enum BodyRenderer {
    Html(HtmlRenderContext<ResponseWriter>),
    Json(JsonBodyRenderer<ResponseWriter>),
    Csv(CsvBodyRenderer),
}

/// Wraps a [`BodyRenderer`] together with the environment, so errors can be
/// reduced to their client-safe form ([`ClientError`]) at this single boundary
/// before they ever reach a format-specific renderer.
///
/// Renderers never see the raw [`anyhow::Error`]; they only receive a
/// [`ClientError`], which already hides every sensitive detail in production.
/// This makes leaking impossible by construction: a renderer cannot emit what
/// it never receives.
pub struct AnyRenderBodyContext {
    renderer: BodyRenderer,
    environment: crate::app_config::DevOrProd,
}

impl AnyRenderBodyContext {
    #[must_use]
    pub fn new(renderer: BodyRenderer, environment: crate::app_config::DevOrProd) -> Self {
        Self {
            renderer,
            environment,
        }
    }

    pub async fn handle_row(&mut self, data: &JsonValue) -> anyhow::Result<()> {
        self.handle_row_with_source(data, None).await
    }

    pub(crate) async fn handle_row_with_source(
        &mut self,
        data: &JsonValue,
        source: Option<(&SqlFile, SourceSpan)>,
    ) -> anyhow::Result<()> {
        log::debug!(
            "<- Rendering properties: {}",
            serde_json::to_string(&data).unwrap_or_else(|e| e.to_string())
        );
        let result = match &mut self.renderer {
            BodyRenderer::Html(render_context) => {
                return render_context
                    .handle_row_with_source(data, source.map(|(_, span)| span))
                    .await;
            }
            BodyRenderer::Json(json_body_renderer) => json_body_renderer.handle_row(data),
            BodyRenderer::Csv(csv_renderer) => csv_renderer.handle_row(data).await,
        };
        if let Some((file, span)) = source {
            at_statement(result, file, Some(span))
        } else {
            result
        }
    }

    pub async fn handle_error(&mut self, error: &anyhow::Error) -> anyhow::Result<()> {
        // The full error is always logged server-side, regardless of the
        // environment and of which format the client requested.
        if !matches!(self.renderer, BodyRenderer::Html(_)) {
            log::error!("{error:#}");
        }
        // Reduce the raw error to its client-safe form ONCE, here, before it
        // reaches any format renderer. In production this strips the source
        // path, the SQL statement, the raw database error, and the backtrace.
        match &mut self.renderer {
            BodyRenderer::Html(html) => {
                let data = html_data(
                    error,
                    &html.app_state,
                    Some(&html.request_context),
                    Some(html.current_statement),
                    true,
                );
                html.handle_error(&data).await
            }
            BodyRenderer::Json(renderer) => {
                renderer.handle_error(&ClientError::new(error, self.environment, None))
            }
            BodyRenderer::Csv(renderer) => {
                renderer
                    .handle_error(&ClientError::new(error, self.environment, None))
                    .await
            }
        }
    }

    pub async fn finish_query(&mut self) -> anyhow::Result<()> {
        match &mut self.renderer {
            BodyRenderer::Html(render_context) => render_context.finish_query().await,
            BodyRenderer::Json(_json_body_renderer) => Ok(()),
            BodyRenderer::Csv(_csv_renderer) => Ok(()),
        }
    }

    pub async fn flush(&mut self) -> anyhow::Result<()> {
        match &mut self.renderer {
            BodyRenderer::Html(HtmlRenderContext { writer, .. })
            | BodyRenderer::Json(JsonBodyRenderer { writer, .. }) => {
                writer.async_flush().await?;
            }
            BodyRenderer::Csv(csv_renderer) => csv_renderer.flush().await?,
        }
        Ok(())
    }

    pub async fn close(self) -> ResponseWriter {
        match self.renderer {
            BodyRenderer::Html(render_context) => render_context.close().await,
            BodyRenderer::Json(json_body_renderer) => json_body_renderer.close(),
            BodyRenderer::Csv(csv_renderer) => csv_renderer.close().await,
        }
    }
}

pub struct JsonBodyRenderer<W: Write> {
    writer: W,
    is_first: bool,
    prefix: &'static [u8],
    suffix: &'static [u8],
    separator: &'static [u8],
}

impl<W: Write> JsonBodyRenderer<W> {
    pub fn new_array(writer: W) -> JsonBodyRenderer<W> {
        let mut renderer = Self {
            writer,
            is_first: true,
            prefix: b"[\n",
            suffix: b"\n]",
            separator: b",\n",
        };
        let _ = renderer.write_prefix();
        renderer
    }
    pub fn new_array_with_first_row(writer: W, first_row: &JsonValue) -> JsonBodyRenderer<W> {
        let mut renderer = Self::new_array(writer);
        let _ = renderer.handle_row(first_row);
        renderer
    }
    pub fn new_jsonlines(writer: W) -> JsonBodyRenderer<W> {
        let mut renderer = Self {
            writer,
            is_first: true,
            prefix: b"",
            suffix: b"",
            separator: b"\n",
        };
        renderer.write_prefix().unwrap();
        renderer
    }
    pub fn new_jsonlines_with_first_row(writer: W, first_row: &JsonValue) -> JsonBodyRenderer<W> {
        let mut renderer = Self::new_jsonlines(writer);
        let _ = renderer.handle_row(first_row);
        renderer
    }
    pub fn new_server_sent_events(writer: W) -> JsonBodyRenderer<W> {
        let mut renderer = Self {
            writer,
            is_first: true,
            prefix: b"data: ",
            suffix: b"\n\n",
            separator: b"\n\ndata: ",
        };
        renderer.write_prefix().unwrap();
        renderer
    }
    fn write_prefix(&mut self) -> anyhow::Result<()> {
        self.writer.write_all(self.prefix)?;
        Ok(())
    }
    pub fn handle_row(&mut self, data: &JsonValue) -> anyhow::Result<()> {
        if self.is_first {
            self.is_first = false;
        } else {
            let _ = self.writer.write_all(self.separator);
        }
        serde_json::to_writer(&mut self.writer, data)?;
        Ok(())
    }
    pub fn handle_error(&mut self, error: &ClientError) -> anyhow::Result<()> {
        self.handle_row(&json!({ "error": error.message() }))
    }

    pub fn close(mut self) -> W {
        let _ = self.writer.write_all(self.suffix);
        self.writer
    }
}

pub struct CsvBodyRenderer {
    // The writer is a large struct, so we store it on the heap
    writer: Box<csv_async::AsyncWriter<AsyncResponseWriter>>,
    columns: Vec<String>,
}

impl CsvBodyRenderer {
    pub async fn new(
        mut writer: ResponseWriter,
        options: &JsonValue,
    ) -> anyhow::Result<CsvBodyRenderer> {
        let mut builder = csv_async::AsyncWriterBuilder::new();
        if let Some(separator) = get_object_str(options, "separator") {
            let &[separator_byte] = separator.as_bytes() else {
                bail!("Invalid csv separator: {separator:?}. It must be a single byte.");
            };
            builder.delimiter(separator_byte);
        }
        if let Some(quote) = get_object_str(options, "quote") {
            let &[quote_byte] = quote.as_bytes() else {
                bail!("Invalid csv quote: {quote:?}. It must be a single byte.");
            };
            builder.quote(quote_byte);
        }
        if let Some(escape) = get_object_str(options, "escape") {
            let &[escape_byte] = escape.as_bytes() else {
                bail!("Invalid csv escape: {escape:?}. It must be a single byte.");
            };
            builder.escape(escape_byte);
        }
        if options
            .get("bom")
            .and_then(JsonValue::as_bool)
            .unwrap_or(false)
        {
            let utf8_bom = b"\xEF\xBB\xBF";
            writer.write_all(utf8_bom)?;
        }
        let mut async_writer = AsyncResponseWriter::new(writer);
        tokio::io::AsyncWriteExt::flush(&mut async_writer).await?;
        let writer = builder.create_writer(async_writer);
        Ok(CsvBodyRenderer {
            writer: Box::new(writer),
            columns: vec![],
        })
    }

    pub async fn handle_row(&mut self, data: &JsonValue) -> anyhow::Result<()> {
        if self.columns.is_empty()
            && let Some(obj) = data.as_object()
        {
            let headers: Vec<String> = obj.keys().map(String::to_owned).collect();
            self.columns = headers;
            self.writer.write_record(&self.columns).await?;
        }

        if let Some(obj) = data.as_object() {
            let col2bytes = |s| {
                let val = obj.get(s);
                let Some(val) = val else {
                    return Cow::Borrowed(&b""[..]);
                };
                if let Some(s) = val.as_str() {
                    Cow::Borrowed(s.as_bytes())
                } else {
                    Cow::Owned(val.to_string().into_bytes())
                }
            };
            let record = self.columns.iter().map(col2bytes);
            self.writer.write_record(record).await?;
        }

        Ok(())
    }

    pub async fn handle_error(&mut self, error: &ClientError) -> anyhow::Result<()> {
        let err_str = error.message();
        if self.columns.is_empty() {
            // The error happened before any header row was written, so there are
            // no columns to align with. Emit a single-field record so the error
            // is still reported instead of an empty record.
            self.writer.write_record([err_str]).await?;
        } else {
            self.writer
                .write_record(
                    self.columns
                        .iter()
                        .enumerate()
                        .map(|(i, _)| if i == 0 { err_str } else { "" })
                        .collect::<Vec<_>>(),
                )
                .await?;
        }
        Ok(())
    }

    pub async fn flush(&mut self) -> anyhow::Result<()> {
        self.writer.flush().await?;
        Ok(())
    }

    pub async fn close(self) -> ResponseWriter {
        self.writer
            .into_inner()
            .await
            .expect("Failed to get inner writer")
            .into_inner()
    }
}

#[allow(clippy::module_name_repetitions)]
pub struct HtmlRenderContext<W: Write> {
    app_state: Arc<AppState>,
    pub writer: W,
    current_component: Option<SplitTemplateRenderer>,
    shell: SplitTemplateRenderer,
    current_statement: usize,
    request_context: RequestContext,
}

const DEFAULT_COMPONENT: &str = "table";
const PAGE_SHELL_COMPONENT: &str = "shell";
const FRAGMENT_SHELL_COMPONENT: &str = "shell-empty";

impl<W: Write> HtmlRenderContext<W> {
    pub async fn new(
        app_state: Arc<AppState>,
        request_context: RequestContext,
        writer: W,
        initial_row: JsonValue,
    ) -> anyhow::Result<HtmlRenderContext<W>> {
        Self::new_with_source(app_state, request_context, writer, initial_row, None).await
    }

    async fn new_with_source(
        app_state: Arc<AppState>,
        request_context: RequestContext,
        mut writer: W,
        initial_row: JsonValue,
        span: Option<SourceSpan>,
    ) -> anyhow::Result<HtmlRenderContext<W>> {
        log::debug!("Creating the shell component for the page");
        let (shell_row, body_row, mut shell_opener) = if get_object_str(&initial_row, "component")
            .is_some_and(Self::is_shell_component)
        {
            (initial_row, None, span)
        } else {
            let default_shell = if request_context.is_embedded {
                FRAGMENT_SHELL_COMPONENT
            } else {
                PAGE_SHELL_COMPONENT
            };
            let added_row = json!({"component": default_shell});
            log::trace!(
                "No shell component found in the first row. Adding the default shell: {added_row}"
            );
            (added_row, Some(initial_row), None)
        };
        let mut shell_component =
            get_object_str(&shell_row, "component").expect("shell should exist");
        if request_context.is_embedded && shell_component != FRAGMENT_SHELL_COMPONENT {
            log::warn!(
                "Embedded pages cannot use a shell component! Ignoring the '{shell_component}' component and its properties: {shell_row}"
            );
            shell_component = FRAGMENT_SHELL_COMPONENT;
            shell_opener = None;
        }
        let shell = Self::create_renderer(
            shell_component,
            Arc::clone(&app_state),
            0,
            request_context.content_security_policy.nonce,
        )
        .await;
        let shell = shell.and_then(|mut renderer| {
            log::debug!("Rendering the shell with properties: {shell_row}");
            renderer.render_start(&mut writer, shell_row)?;
            Ok(renderer)
        });
        let mut shell = at_statement(shell, &request_context.sql_file, shell_opener)?;
        shell.context.opener = shell_opener;

        let mut initial_context = HtmlRenderContext {
            app_state,
            writer,
            current_component: None,
            shell,
            current_statement: 1,
            request_context,
        };

        if let Some(row) = body_row {
            initial_context.handle_row_with_source(&row, span).await?;
        }

        Ok(initial_context)
    }

    fn is_shell_component(component: &str) -> bool {
        component.starts_with(PAGE_SHELL_COMPONENT)
    }

    async fn handle_component(
        &mut self,
        component_name: &str,
        data: &JsonValue,
        span: Option<SourceSpan>,
    ) -> anyhow::Result<()> {
        let result = if Self::is_shell_component(component_name) {
            Err(Diagnostic::new("There cannot be more than a single shell per page")
                .hint(format!("Use {component_name} as the first component that displays content, or remove it."))
                .into())
        } else if component_name == "log" {
            handle_log_component(
                &self.request_context.source_path,
                Some(self.current_statement),
                data,
            )
        } else {
            // A closing failure belongs to the previous component.
            self.close_component()?;
            match self.start_component(component_name, data).await {
                Ok(_) => {
                    self.current_component
                        .as_mut()
                        .expect("just started the current component")
                        .context
                        .opener = span;
                    Ok(())
                }
                Err(error)
                    if HeaderComponent::try_from(component_name).is_ok()
                        && error.downcast_ref::<ErrorWithStatus>()
                            == Some(&ErrorWithStatus { status: StatusCode::NOT_FOUND }) =>
                {
                    Err(Diagnostic::new(format!(
                        "The {component_name} component came after page content"
                    ))
                    .hint(format!(
                        "Move the {component_name} before the first component that displays content."
                    ))
                    .into())
                }
                Err(error) => Err(error),
            }
        };
        at_statement(result, &self.request_context.sql_file, span)
    }

    pub async fn handle_row(&mut self, data: &JsonValue) -> anyhow::Result<()> {
        self.handle_row_with_source(data, None).await
    }

    async fn handle_row_with_source(
        &mut self,
        data: &JsonValue,
        span: Option<SourceSpan>,
    ) -> anyhow::Result<()> {
        if let Some(component_name) = get_object_str(data, "component") {
            return self.handle_component(component_name, data, span).await;
        }
        if self.current_component.is_none() {
            self.start_component(DEFAULT_COMPONENT, &JsonValue::Null)
                .await?;
        }
        let component = self
            .current_component
            .as_mut()
            .expect("just started the current component");
        let file = &self.request_context.sql_file;
        at_statement(
            component.render_item(&mut self.writer, data.clone()),
            file,
            span,
        )?;
        at_statement(
            self.shell.render_item(&mut self.writer, JsonValue::Null),
            file,
            self.shell.context.opener,
        )
    }

    #[allow(clippy::unused_async, unknown_lints, clippy::unused_async_trait_impl)]
    pub async fn finish_query(&mut self) -> anyhow::Result<()> {
        log::debug!("-> Query {} finished", self.current_statement);
        self.current_statement += 1;
        Ok(())
    }

    /// Renders an already-reduced, client-safe error into the page.
    pub async fn handle_error(&mut self, data: &JsonValue) -> anyhow::Result<()> {
        self.close_component()?;
        let saved_component = self.start_component("error", data).await?;
        self.close_component()?;
        self.current_component = saved_component;
        Ok(())
    }

    /// Reduces a raw error to its client-safe form and renders it. Used for
    /// errors that arise during HTML rendering itself (e.g. while closing a
    /// component), where the page is already committed to HTML.
    pub async fn handle_result<R>(&mut self, result: &anyhow::Result<R>) -> anyhow::Result<()> {
        if let Err(error) = result {
            let data = html_data(
                error,
                &self.app_state,
                Some(&self.request_context),
                Some(self.current_statement),
                true,
            );
            self.handle_error(&data).await
        } else {
            Ok(())
        }
    }

    pub async fn handle_result_and_log<R>(&mut self, result: &anyhow::Result<R>) {
        if let Err(e) = self.handle_result(result).await {
            log::error!("{e:#}");
        }
    }

    async fn create_renderer(
        component: &str,
        app_state: Arc<AppState>,
        component_index: usize,
        nonce: u64,
    ) -> anyhow::Result<SplitTemplateRenderer> {
        let split_template = app_state
            .all_templates
            .get_sourced_template(&app_state, component)
            .await?;
        Ok(SplitTemplateRenderer::new(
            split_template,
            app_state,
            component_index,
            nonce,
        ))
    }

    /// Start a component after the previous component has been closed.
    async fn start_component(
        &mut self,
        component: &str,
        data: &JsonValue,
    ) -> anyhow::Result<Option<SplitTemplateRenderer>> {
        let current_component_index = self
            .current_component
            .as_ref()
            .map_or(1, |c| c.component_index);
        let template = Self::create_renderer(
            component,
            Arc::clone(&self.app_state),
            current_component_index + 1,
            self.request_context.content_security_policy.nonce,
        )
        .await?;
        let old_component = self.current_component.replace(template);
        let current = self
            .current_component
            .as_mut()
            .expect("just set the current component");
        current.render_start(&mut self.writer, data.clone())?;
        Ok(old_component)
    }

    fn close_component(&mut self) -> anyhow::Result<()> {
        if let Some(component) = self.current_component.as_mut() {
            at_statement(
                component.render_end(&mut self.writer),
                &self.request_context.sql_file,
                component.context.opener,
            )?;
        }
        Ok(())
    }

    pub async fn close(mut self) -> W {
        let res = self.close_component();
        self.handle_result_and_log(&res).await;
        let res = at_statement(
            self.shell.render_end(&mut self.writer),
            &self.request_context.sql_file,
            self.shell.context.opener,
        );
        self.handle_result_and_log(&res).await;
        self.writer
    }
}

fn handle_log_component(
    source_path: &Path,
    current_statement: Option<usize>,
    data: &JsonValue,
) -> anyhow::Result<()> {
    let level_name = get_object_str(data, "level").unwrap_or("info");
    let log_level = log::Level::from_str(level_name).with_context(|| "Invalid log level value")?;

    let mut target = format!("sqlpage::log from \"{}\"", source_path.display());
    if let Some(current_statement) = current_statement {
        write!(&mut target, " statement {current_statement}")?;
    }

    let message = get_object_str(data, "message").context("log: missing property 'message'")?;
    log::log!(target: &target, log_level, "{message}");
    Ok(())
}

struct HandlebarWriterOutput<W: Write>(W);

impl<W: Write> handlebars::Output for HandlebarWriterOutput<W> {
    fn write(&mut self, seg: &str) -> std::io::Result<()> {
        Write::write_all(&mut self.0, seg.as_bytes())
    }
}

struct ComponentContext {
    handlebars: handlebars::Context,
    opener: Option<SourceSpan>,
}

pub struct SplitTemplateRenderer {
    split_template: Arc<SourcedTemplate>,
    // LocalVars is a large struct, so we store it on the heap
    local_vars: Option<Box<handlebars::LocalVars>>,
    context: Box<ComponentContext>,
    app_state: Arc<AppState>,
    row_index: usize,
    component_index: usize,
    nonce: u64,
}

const _: () = assert!(
    size_of::<SplitTemplateRenderer>() <= 64,
    "SplitTemplateRenderer should be small enough to be allocated on the stack"
);

impl SplitTemplateRenderer {
    fn new(
        split_template: Arc<SourcedTemplate>,
        app_state: Arc<AppState>,
        component_index: usize,
        nonce: u64,
    ) -> Self {
        Self {
            split_template,
            local_vars: None,
            app_state,
            row_index: 0,
            context: Box::new(ComponentContext {
                handlebars: handlebars::Context::null(),
                opener: None,
            }),
            component_index,
            nonce,
        }
    }
    fn render_start<W: Write>(&mut self, writer: W, data: JsonValue) -> anyhow::Result<()> {
        log::trace!(
            "Starting rendering of a template{} with the following top-level parameters: {data}",
            self.split_template
                .parts
                .name()
                .map(|n| format!(" ('{n}')"))
                .unwrap_or_default(),
        );
        let mut render_context = handlebars::RenderContext::new(None);
        let blk = render_context
            .block_mut()
            .expect("context created without block");
        blk.set_local_var("component_index", self.component_index.into());
        blk.set_local_var("csp_nonce", self.nonce.into());

        *self.context.handlebars.data_mut() = data;
        let mut output = HandlebarWriterOutput(writer);
        self.split_template
            .parts
            .before_list
            .render(
                &self.app_state.all_templates.handlebars,
                &self.context.handlebars,
                &mut render_context,
                &mut output,
            )
            .map_err(|error| self.split_template.render_error(error))?;
        let blk = render_context.block_mut();
        if let Some(blk) = blk {
            let local_vars = std::mem::take(blk.local_variables_mut());
            self.local_vars = Some(Box::new(local_vars));
        }
        self.row_index = 0;
        Ok(())
    }

    fn render_item<W: Write>(&mut self, writer: W, data: JsonValue) -> anyhow::Result<()> {
        log::trace!("Rendering a new item in the page: {data:?}");
        if let Some(local_vars) = self.local_vars.take() {
            let mut render_context = handlebars::RenderContext::new(None);
            let blk = render_context
                .block_mut()
                .expect("context created without block");
            *blk.local_variables_mut() = *local_vars;
            let mut blk = BlockContext::new();
            blk.set_base_value(data);
            blk.set_local_var("component_index", self.component_index.into());
            blk.set_local_var("row_index", self.row_index.into());
            blk.set_local_var("csp_nonce", self.nonce.into());
            render_context.push_block(blk);
            let mut output = HandlebarWriterOutput(writer);
            self.split_template
                .parts
                .list_content
                .render(
                    &self.app_state.all_templates.handlebars,
                    &self.context.handlebars,
                    &mut render_context,
                    &mut output,
                )
                .map_err(|error| self.split_template.render_error(error))?;
            render_context.pop_block();
            let blk = render_context.block_mut();
            if let Some(blk) = blk {
                let local_vars = std::mem::take(blk.local_variables_mut());
                self.local_vars = Some(Box::new(local_vars));
            }
            self.row_index += 1;
        }
        Ok(())
    }

    fn render_end<W: Write>(&mut self, writer: W) -> anyhow::Result<()> {
        log::trace!(
            "Closing a template {}",
            self.split_template
                .parts
                .name()
                .map(|name| format!("('{name}')"))
                .unwrap_or_default(),
        );
        if let Some(mut local_vars) = self.local_vars.take() {
            let mut render_context = handlebars::RenderContext::new(None);
            local_vars.put("row_index", self.row_index.into());
            local_vars.put("component_index", self.component_index.into());
            local_vars.put("csp_nonce", self.nonce.into());
            log::trace!(
                "Rendering the after_list template with the following local variables: {local_vars:?}"
            );
            *render_context
                .block_mut()
                .expect("ctx created without block")
                .local_variables_mut() = *local_vars;
            let mut output = HandlebarWriterOutput(writer);
            self.split_template
                .parts
                .after_list
                .render(
                    &self.app_state.all_templates.handlebars,
                    &self.context.handlebars,
                    &mut render_context,
                    &mut output,
                )
                .map_err(|error| self.split_template.render_error(error))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_config;
    use crate::templates::split_template;
    use handlebars::Template;

    #[actix_web::rt::test(system = "crate::test_database::System")]
    async fn test_split_template_render() -> anyhow::Result<()> {
        let template = Template::compile(
            "Hello {{name}} !\
        {{#each_row}} ({{x}} : {{../name}}) {{/each_row}}\
        Goodbye {{name}}",
        )?;
        let split = split_template(template);
        let mut output = Vec::new();
        let config = app_config::tests::test_config();
        let app_state = Arc::new(crate::test_database::app_state(&config).await.unwrap());
        let mut rdr = SplitTemplateRenderer::new(
            Arc::new(SourcedTemplate::from_split(split)),
            app_state,
            0,
            0,
        );
        rdr.render_start(&mut output, json!({"name": "SQL"}))?;
        rdr.render_item(&mut output, json!({"x": 1}))?;
        rdr.render_item(&mut output, json!({"x": 2}))?;
        rdr.render_end(&mut output)?;
        assert_eq!(
            String::from_utf8_lossy(&output),
            "Hello SQL ! (1 : SQL)  (2 : SQL) Goodbye SQL"
        );
        Ok(())
    }

    #[actix_web::rt::test(system = "crate::test_database::System")]
    async fn inline_partials_defined_before_each_row_render_in_every_part() -> anyhow::Result<()> {
        let template = Template::compile(
            "{{#*inline \"item\"}}[{{x}}]{{/inline}}\
            {{> item x=\"start\"}}{{#each_row}}{{> item}}{{/each_row}}{{> item x=\"end\"}}",
        )?;
        let split = split_template(template);
        let mut output = Vec::new();
        let config = app_config::tests::test_config();
        let app_state = Arc::new(crate::test_database::app_state(&config).await.unwrap());
        let mut rdr = SplitTemplateRenderer::new(
            Arc::new(SourcedTemplate::from_split(split)),
            app_state,
            0,
            0,
        );
        rdr.render_start(&mut output, json!(null))?;
        rdr.render_item(&mut output, json!({"x": 1}))?;
        rdr.render_item(&mut output, json!({"x": 2}))?;
        rdr.render_end(&mut output)?;
        assert_eq!(String::from_utf8_lossy(&output), "[start][1][2][end]");
        Ok(())
    }

    #[actix_web::rt::test(system = "crate::test_database::System")]
    async fn test_delayed() -> anyhow::Result<()> {
        let template = Template::compile(
            "{{#each_row}}<b> {{x}} {{#delay}} {{x}} </b>{{/delay}}{{/each_row}}{{flush_delayed}}",
        )?;
        let split = split_template(template);
        let mut output = Vec::new();
        let config = app_config::tests::test_config();
        let app_state = Arc::new(crate::test_database::app_state(&config).await.unwrap());
        let mut rdr = SplitTemplateRenderer::new(
            Arc::new(SourcedTemplate::from_split(split)),
            app_state,
            0,
            0,
        );
        rdr.render_start(&mut output, json!(null))?;
        rdr.render_item(&mut output, json!({"x": 1}))?;
        rdr.render_item(&mut output, json!({"x": 2}))?;
        rdr.render_end(&mut output)?;
        assert_eq!(
            String::from_utf8_lossy(&output),
            "<b> 1 <b> 2  2 </b> 1 </b>"
        );
        Ok(())
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum HeaderComponent {
    StatusCode,
    HttpHeader,
    Redirect,
    Json,
    Csv,
    Cookie,
    Authentication,
    Download,
    Log,
}

impl TryFrom<&str> for HeaderComponent {
    type Error = ();
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s {
            "status_code" => Ok(Self::StatusCode),
            "http_header" => Ok(Self::HttpHeader),
            "redirect" => Ok(Self::Redirect),
            "json" => Ok(Self::Json),
            "csv" => Ok(Self::Csv),
            "cookie" => Ok(Self::Cookie),
            "authentication" => Ok(Self::Authentication),
            "download" => Ok(Self::Download),
            "log" => Ok(Self::Log),
            _ => Err(()),
        }
    }
}
