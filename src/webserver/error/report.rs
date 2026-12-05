//! HTML error fields and the plain-text clipboard report are built from the same facts.
use super::super::database::{
    DbInfo, SupportedDatabase,
    diagnostic::{CachedFileError, ParseFailure, SourceLine, SqlLocation, excerpt},
    error_highlighting::NiceDatabaseError,
    sql::dialect::parser_dialect,
};
use super::super::http::RequestContext;
use super::super::http_request_info::DiagnosticForm;
use actix_web::HttpMessage as _;
use serde::Serialize;
use std::fmt::Write as _;
use std::path::Path;
use std::rc::Rc;

#[derive(Debug)]
pub(crate) struct LateHeader(pub String);

impl std::fmt::Display for LateHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "The {} component cannot be used after data has already been sent to the client's browser",
            self.0
        )
    }
}

impl std::error::Error for LateHeader {}

#[derive(Default, Serialize)]
pub(super) struct Report {
    stage: String,
    title: String,
    file: Option<String>,
    location: Option<String>,
    lines: Vec<SourceLine>,
    hint: Option<String>,
    sent_sql: Option<String>,
    causes: Vec<String>,
    request: Option<String>,
    runtime: String,
    database: String,
    headers: Vec<(String, String)>,
    body: Vec<(String, String)>,
    copy_text: String,
}

impl Report {
    pub(super) fn new(
        error: &anyhow::Error,
        db: &DbInfo,
        context: Option<&RequestContext>,
    ) -> Self {
        let mut report = Self {
            stage: "SQLPage".into(),
            title: error.to_string(),
            file: context.map(|ctx| ctx.source_path.display().to_string()),
            ..Self::default()
        };
        if let Some(source) = error
            .chain()
            .find_map(|e| e.downcast_ref::<CachedFileError>())
            && let Some(parse) = source.cause.downcast_ref::<ParseFailure>()
        {
            report.stage = match parse.location {
                SqlLocation::Token(_) => "SQLPage tokenizer",
                _ => "SQLPage parser",
            }
            .into();
            report.title.clone_from(&parse.title);
            report.source(&source.path, Some(&source.text), Some(&parse.location), db);
        } else if let Some(problem) = error
            .chain()
            .find_map(|e| e.downcast_ref::<NiceDatabaseError>())
        {
            report.stage = db.database_type.display_name().into();
            if let sqlx::error::Error::Database(native) = &problem.db_err {
                native.message().clone_into(&mut report.title);
                if let Some(code) = native.code() {
                    let _ = write!(report.stage, " / {code}");
                    if db.database_type == SupportedDatabase::Sqlite && code == "1299" {
                        report.hint =
                            Some("SQLite requires a non-NULL value for this column.".into());
                    }
                }
            } else {
                report.title = problem.db_err.to_string();
            }
            report.sent_sql = Some(problem.query.clone());
            let location = problem.location();
            report.source(
                &problem.source_file,
                problem.source.as_deref(),
                location.as_ref(),
                db,
            );
        } else if let Some(header) = error.downcast_ref::<LateHeader>() {
            report.stage = "SQLPage component".into();
            report.title = format!("The {} component came after page content", header.0);
            report.hint = Some(format!(
                "Move the {} before the first component that displays content.",
                header.0
            ));
        } else {
            // Keep contexts which would otherwise be lost, including the native cause.
            for cause in error.chain().skip(1) {
                let text = cause.to_string();
                if !report.title.contains(&text) && !report.causes.contains(&text) {
                    report.causes.push(text);
                }
            }
        }
        report.runtime = format!("SQLPage {}", env!("CARGO_PKG_VERSION"));
        let driver = if db.kind == sqlx::any::AnyKind::Odbc {
            "ODBC"
        } else {
            "native"
        };
        report.database = format!("{} ({driver} driver)", db.dbms_name);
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
            if !sensitive {
                self.headers.push((name.to_string(), value.into_owned()));
            }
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
        let mut report = format!("{}\nSource: {}", self.title, self.stage);
        if let Some(file) = &self.file {
            let _ = write!(report, "\nFile: {file}");
            if let Some(location) = &self.location {
                let _ = write!(report, " ({location})");
            }
        }
        if let Some(hint) = &self.hint {
            let _ = write!(report, "\n{hint}");
        }
        if !self.lines.is_empty() {
            report.push_str("\n\nSource SQL");
            for line in &self.lines {
                let _ = write!(report, "\n{}", line.text());
            }
        }
        if let Some(sql) = &self.sent_sql {
            let _ = write!(report, "\n\nSQL sent to database\n{sql}");
        }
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
