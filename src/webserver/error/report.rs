//! HTML error fields and the plain-text clipboard report are built from the same facts.
use super::super::database::{
    DbInfo, SupportedDatabase,
    diagnostic::{
        CachedFileError, FunctionFailure, ParseFailure, SourceLine, SqlLocation, SqlSource, excerpt,
    },
    error_highlighting::NiceDatabaseError,
    sql::dialect::parser_dialect,
};
use super::super::http::RequestContext;
use super::super::http_request_info::DiagnosticForm;
use crate::diagnostic::Diagnostic;
use actix_web::HttpMessage as _;
use serde::Serialize;
use std::fmt::Write as _;
use std::path::Path;
use std::rc::Rc;

#[derive(Serialize)]
pub(super) struct Report {
    stage: String,
    #[serde(flatten)]
    diagnostic: Diagnostic,
    file: Option<String>,
    location: Option<String>,
    lines: Vec<SourceLine>,
    sent_sql: Option<String>,
    causes: Vec<String>,
    request: Option<String>,
    runtime: String,
    database: String,
    body: Vec<(String, String)>,
    copy_text: String,
}

fn from_error_chain(
    error: &anyhow::Error,
    source: Option<&SqlSource>,
) -> (Diagnostic, Vec<String>) {
    let location = error.downcast_ref::<SqlLocation>().map(ToString::to_string);
    let source_label = source.map(ToString::to_string);
    let authored = error.downcast_ref::<Diagnostic>();
    let authored_text = authored.map(ToString::to_string);
    let function_failure = error.downcast_ref::<FunctionFailure>();
    let function_context = function_failure.map(ToString::to_string);
    let function_message = function_failure
        .filter(|_| authored.is_none())
        .map(|failure| failure.message.as_str());
    // These contexts already have their own presentation. Keep every other cause
    // verbatim, including multiline dependency messages.
    let mut messages = error.chain().map(ToString::to_string).filter(|text| {
        Some(text) != source_label.as_ref()
            && Some(text) != location.as_ref()
            && Some(text) != authored_text.as_ref()
            && Some(text) != function_context.as_ref()
            && Some(text.as_str()) != function_message
    });
    let diagnostic = authored.cloned().unwrap_or_else(|| {
        let message =
            function_message.map_or_else(|| messages.next().unwrap_or_default(), str::to_owned);
        Diagnostic::from_text(&message, "Error details")
    });
    let mut causes = Vec::new();
    for cause in messages {
        if cause != diagnostic.title && !causes.contains(&cause) {
            causes.push(cause);
        }
    }
    (diagnostic, causes)
}

impl Report {
    pub(super) fn new(
        error: &anyhow::Error,
        db: &DbInfo,
        context: Option<&RequestContext>,
    ) -> Self {
        let cached = error.downcast_ref::<CachedFileError>();
        let source = cached
            .map(|cached| &cached.source)
            .or_else(|| error.downcast_ref::<SqlSource>());
        let error = cached.map_or(error, |cached| cached.cause.as_ref());
        let (diagnostic, causes) = if let Some(parse) = error.downcast_ref::<ParseFailure>() {
            (
                Diagnostic::from_text(&parse.title, "Parser message"),
                Vec::new(),
            )
        } else if let Some(problem) = error.downcast_ref::<NiceDatabaseError>() {
            let message = match &problem.db_err {
                sqlx::error::Error::Database(native) => {
                    std::borrow::Cow::Borrowed(native.message())
                }
                other => std::borrow::Cow::Owned(other.to_string()),
            };
            (
                Diagnostic::from_text(&message, "Database message"),
                Vec::new(),
            )
        } else {
            from_error_chain(error, source)
        };
        let driver = if db.kind == sqlx::any::AnyKind::Odbc {
            "ODBC"
        } else {
            "native"
        };
        let mut report = Self {
            stage: error
                .downcast_ref::<FunctionFailure>()
                .map_or_else(|| "SQLPage".into(), |failure| failure.function.to_string()),
            diagnostic,
            file: context.map(|ctx| ctx.source_path.display().to_string()),
            location: None,
            lines: Vec::new(),
            sent_sql: None,
            causes,
            request: None,
            runtime: format!("SQLPage {}", env!("CARGO_PKG_VERSION")),
            database: format!("{} ({driver} driver)", db.dbms_name),
            body: Vec::new(),
            copy_text: String::new(),
        };
        if let Some(source) = source {
            report.source(&source.path, Some(&source.text), Some(&source.location), db);
        }
        if let Some(parse) = error.downcast_ref::<ParseFailure>() {
            report.stage = match parse.location {
                SqlLocation::Token(_) => "SQLPage tokenizer",
                _ => "SQLPage parser",
            }
            .into();
        } else if let Some(problem) = error.downcast_ref::<NiceDatabaseError>() {
            report.stage = db.database_type.display_name().into();
            if let sqlx::error::Error::Database(native) = &problem.db_err
                && let Some(code) = native.code()
            {
                let _ = write!(report.stage, " / {code}");
                if db.database_type == SupportedDatabase::Sqlite && code == "1299" {
                    report.diagnostic = report
                        .diagnostic
                        .hint("SQLite requires a non-NULL value for this column.");
                }
            }
            report.sent_sql = Some(problem.query.clone());
            let location = problem.location();
            report.source(
                &problem.source_file,
                problem.source.as_deref(),
                location.as_ref(),
                db,
            );
        }
        report.copy_text = report.plain_text();
        if let Some(ctx) = context {
            report.add_request(ctx);
        }
        report
    }

    fn add_request(&mut self, ctx: &RequestContext) {
        let req = &ctx.http_request;
        let request = format!("{} {}", req.method(), req.uri());
        let _ = write!(self.copy_text, "\n\n{request} {:?}", req.version());
        self.request = Some(request);
        let mut headers: Vec<_> = req.headers().iter().collect();
        headers.sort_by_key(|(name, _)| name.as_str());
        for (name, value) in headers {
            let sensitive = matches!(
                name.as_str(),
                "cookie" | "authorization" | "proxy-authorization"
            );
            let value = if sensitive && !ctx.copy_credentials {
                "[redacted]".into()
            } else {
                String::from_utf8_lossy(value.as_bytes())
            };
            let _ = write!(self.copy_text, "\n{name}: {value}");
        }
        self.body = ctx.request.diagnostic_body();
        if let Some(form) = req.extensions().get::<Rc<DiagnosticForm>>() {
            form.append_to_report(&mut self.copy_text);
        } else {
            for (label, value) in &self.body {
                let _ = write!(self.copy_text, "\n\n{label}\n{value}");
            }
        }
    }

    fn source(
        &mut self,
        path: &Path,
        text: Option<&str>,
        location: Option<&SqlLocation>,
        db: &DbInfo,
    ) {
        self.file = Some(path.display().to_string());
        self.location = location.map(ToString::to_string);
        if let Some((text, location)) = text.zip(location) {
            self.lines = excerpt(text, parser_dialect(db.database_type).as_ref(), location);
        }
    }

    fn plain_text(&self) -> String {
        let mut report = format!("{}\nSource: {}", self.diagnostic.title, self.stage);
        if let Some(file) = &self.file {
            let _ = write!(report, "\nFile: {file}");
            if let Some(location) = &self.location {
                let _ = write!(report, " ({location})");
            }
        }
        let _ = self.diagnostic.write_advice(&mut report);
        if !self.lines.is_empty() {
            report.push_str("\n\nSource SQL");
            for line in &self.lines {
                let _ = write!(report, "\n{}", line.text());
            }
        }
        if let Some(sql) = &self.sent_sql {
            let _ = write!(report, "\n\nSQL sent to database\n{sql}");
        }
        let _ = self.diagnostic.write_details(&mut report);
        if !self.causes.is_empty() {
            let _ = write!(report, "\n\n{}", self.causes.join("\n"));
        }
        let _ = write!(
            report,
            "\n\nRuntime: {}\nDatabase: {}",
            self.runtime, self.database
        );
        report
    }
}
