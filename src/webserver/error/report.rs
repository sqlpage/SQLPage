//! HTML error fields and the plain-text clipboard report are built from the same facts.
use super::super::database::{
    DbInfo, SupportedDatabase,
    diagnostic::{
        FunctionFailure, ParseFailure, SourceLine, SqlLocation, SqlSource, excerpt, full_source,
    },
    error_highlighting::{DatabaseFailure, DriverQueryPosition},
    sql::dialect::parser_dialect,
};
use super::super::http::RequestContext;
use crate::diagnostic::{Annotation, Diagnostic};
use crate::templates::TemplateFailure;
use handlebars::{RenderError, RenderErrorReason, TemplateError, TemplateErrorReason};
use serde::Serialize;
use std::fmt::Write as _;

#[derive(Serialize)]
pub(super) struct Report {
    stage: String,
    #[serde(flatten)]
    diagnostic: Diagnostic,
    file: Option<String>,
    location: Option<String>,
    lines: Vec<SourceLine>,
    source_heading: &'static str,
    caller: Option<SourceExcerpt>,
    sent_sql: Option<String>,
    sent_source: Option<SourceExcerpt>,
    internal_sql: Option<SourceExcerpt>,
    causes: Vec<String>,
    request: Option<String>,
    runtime: String,
    database: String,
    body: Vec<(String, String)>,
    copy_text: String,
}

#[derive(Serialize)]
struct SourceExcerpt {
    file: String,
    location: String,
    lines: Vec<SourceLine>,
}

impl SourceExcerpt {
    fn write_to(&self, out: &mut String) {
        let _ = write!(out, "\n\n{} ({})", self.file, self.location);
        for line in &self.lines {
            let _ = write!(out, "\n{}", line.text());
        }
    }
}

fn from_error_chain(
    error: &anyhow::Error,
    primary: Option<Diagnostic>,
    function: Option<&FunctionFailure>,
    has_template_source: bool,
) -> (Diagnostic, Vec<String>) {
    let authored = Annotation::<Diagnostic>::find(error).or_else(|| {
        error
            .chain()
            .find_map(|cause| cause.downcast_ref::<Diagnostic>())
    });
    let mut diagnostic = primary.or_else(|| authored.cloned());
    let mut causes = Vec::new();
    let mut inside_function = function.is_none();
    for cause in error.chain() {
        // These diagnostics already present the dependency's error.
        if cause.is::<DatabaseFailure>() || cause.is::<ParseFailure>() {
            break;
        }
        if cause.is::<Annotation<FunctionFailure>>() {
            inside_function = true;
            continue;
        }
        if cause.is::<Annotation<SqlSource>>()
            || cause.is::<Annotation<SqlLocation>>()
            || cause.is::<Annotation<Diagnostic>>()
            || cause.is::<Annotation<TemplateFailure>>()
            || cause.is::<Diagnostic>()
        {
            continue;
        }
        if has_template_source {
            let reason = cause
                .downcast_ref::<RenderError>()
                .map(|error| error.reason() as &dyn std::error::Error)
                .or_else(|| {
                    cause
                        .downcast_ref::<TemplateError>()
                        .map(|error| error.reason() as &dyn std::error::Error)
                });
            if let Some(reason) = reason {
                diagnostic.get_or_insert_with(|| {
                    Diagnostic::from_text(&reason.to_string(), "Template message")
                });
                continue;
            }
            if cause.is::<RenderErrorReason>() || cause.is::<TemplateErrorReason>() {
                continue;
            }
        }
        let message = cause.to_string();
        if diagnostic.is_none() && inside_function && !has_template_source {
            diagnostic = Some(Diagnostic::from_text(&message, "Error details"));
        } else {
            causes.push(message);
        }
    }
    (
        diagnostic.unwrap_or_else(|| Diagnostic::new("SQLPage error")),
        causes,
    )
}

impl Report {
    pub(super) fn new(
        error: &anyhow::Error,
        db: &DbInfo,
        context: Option<&RequestContext>,
    ) -> Self {
        let source = Annotation::<SqlSource>::find(error);
        let template = Annotation::<TemplateFailure>::find(error);
        let function = Annotation::<FunctionFailure>::find(error);
        let parse = error
            .chain()
            .find_map(|cause| cause.downcast_ref::<ParseFailure>());
        let database = error
            .chain()
            .find_map(|cause| cause.downcast_ref::<DatabaseFailure>());
        let primary = if let Some(parse) = parse {
            Some(Diagnostic::from_text(&parse.message(), "Parser message"))
        } else if let Some(problem) = database {
            let message = match &problem.db_err {
                sqlx::error::Error::Database(native) => {
                    std::borrow::Cow::Borrowed(native.message())
                }
                other => std::borrow::Cow::Owned(other.to_string()),
            };
            Some(Diagnostic::from_text(&message, "Database message"))
        } else {
            None
        };
        let (diagnostic, causes) = from_error_chain(error, primary, function, template.is_some());
        let driver = if db.kind == sqlx::any::AnyKind::Odbc {
            "ODBC"
        } else {
            "native"
        };
        let mut report = Self {
            stage: function
                .map_or_else(|| "SQLPage".into(), |failure| failure.function.to_string()),
            diagnostic,
            file: context.map(|ctx| ctx.source_path.display().to_string()),
            location: None,
            lines: Vec::new(),
            source_heading: "Source SQL",
            caller: None,
            sent_sql: None,
            sent_source: None,
            internal_sql: None,
            causes,
            request: None,
            runtime: format!("SQLPage {}", env!("CARGO_PKG_VERSION")),
            database: format!("{} ({driver} driver)", db.dbms_name),
            body: Vec::new(),
            copy_text: String::new(),
        };
        if let Some(template) = template {
            report.add_template(template, source, db);
        } else if let Some(source) = source {
            report.file = Some(source.path.display().to_string());
            report.location = Some(source.location.to_string());
            let dialect = parser_dialect(db.database_type);
            report.lines = excerpt(&source.text, Some(dialect.as_ref()), &source.location);
        }
        if let Some(parse) = parse {
            report.stage = match parse {
                ParseFailure::Tokenizer(_) => "SQLPage tokenizer",
                ParseFailure::Statement { .. } => "SQLPage parser",
            }
            .into();
        } else if let Some(problem) = database {
            report.add_database_query(problem, db);
        }
        report.copy_text = report.plain_text();
        if let Some(ctx) = context {
            report.add_request(ctx);
        }
        report
    }

    fn add_template(
        &mut self,
        template: &TemplateFailure,
        source: Option<&SqlSource>,
        db: &DbInfo,
    ) {
        self.stage = "Handlebars".into();
        self.source_heading = "Source template";
        self.file = Some(template.path.display().to_string());
        if let Some((line, column)) = template.position {
            let location = SqlLocation::Token(sqlparser::tokenizer::Location::new(
                line as u64,
                column as u64,
            ));
            self.location = Some(location.to_string());
            self.lines = excerpt(&template.source, None, &location);
        }
        if let Some(source) = source {
            let dialect = parser_dialect(db.database_type);
            self.caller = Some(SourceExcerpt {
                file: source.path.display().to_string(),
                location: source.location.to_string(),
                lines: excerpt(&source.text, Some(dialect.as_ref()), &source.location),
            });
        }
    }

    fn add_database_query(&mut self, problem: &DatabaseFailure, db: &DbInfo) {
        self.stage = db.database_type.display_name().into();
        if let sqlx::error::Error::Database(native) = &problem.db_err {
            if let Some(code) = native.code() {
                let _ = write!(self.stage, " / {code}");
                if db.database_type == SupportedDatabase::Sqlite && code == "1299" {
                    self.diagnostic.hint =
                        Some("SQLite requires a non-NULL value for this column.".into());
                }
            }
            if let Some(context) = native
                .try_downcast_ref::<sqlx::postgres::PgDatabaseError>()
                .and_then(sqlx::postgres::PgDatabaseError::r#where)
            {
                self.diagnostic = self
                    .diagnostic
                    .clone()
                    .detail("PostgreSQL context", context);
            }
        }
        self.sent_sql = Some(problem.query.clone());
        let dialect = parser_dialect(db.database_type);
        match problem.driver_position() {
            Some(DriverQueryPosition::Sent(location)) => {
                self.sent_source = Some(SourceExcerpt {
                    file: "SQL sent to database".into(),
                    location: location.to_string(),
                    lines: full_source(&problem.query, dialect.as_ref(), &location),
                });
            }
            Some(DriverQueryPosition::Internal { query, location }) => {
                self.internal_sql = Some(SourceExcerpt {
                    file: "SQL generated inside PostgreSQL".into(),
                    location: location.to_string(),
                    lines: full_source(query, dialect.as_ref(), &location),
                });
            }
            None => {}
        }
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
            let value = if sensitive {
                "[redacted]".into()
            } else {
                String::from_utf8_lossy(value.as_bytes())
            };
            let _ = write!(self.copy_text, "\n{name}: {value}");
        }
        self.body = ctx.request.diagnostic_body();
        for (label, value) in &self.body {
            let _ = write!(self.copy_text, "\n\n{label}\n{value}");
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
            let _ = write!(report, "\n\n{}", self.source_heading);
            for line in &self.lines {
                let _ = write!(report, "\n{}", line.text());
            }
        }
        if let Some(caller) = &self.caller {
            report.push_str("\n\nSQL that rendered this component");
            caller.write_to(&mut report);
        }
        if let Some(frame) = &self.sent_source {
            frame.write_to(&mut report);
        } else if let Some(sql) = &self.sent_sql {
            let _ = write!(report, "\n\nSQL sent to database\n{sql}");
        }
        if let Some(frame) = &self.internal_sql {
            frame.write_to(&mut report);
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
