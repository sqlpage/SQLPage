use super::content::markdown_pages;
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use sqlx::{query::query, sqlite::SqliteConnection};
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Function {
    icon: Option<String>,
    since: Option<String>,
    category: String,
    summary: String,
    return_type: Option<String>,
    #[serde(default)]
    parameters: Vec<Parameter>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Parameter {
    name: String,
    r#type: String,
    description: String,
    #[serde(default)]
    required: bool,
}

pub(super) async fn insert(db: &mut SqliteConnection, site: &Path) -> Result<()> {
    for (path, function, body) in
        markdown_pages::<Function>(&site.join("sqlpage/content/functions"))?
    {
        let name = path
            .file_stem()
            .and_then(std::ffi::OsStr::to_str)
            .with_context(|| format!("Expected a function name in {}", path.display()))?;
        ensure!(!body.is_empty(), "Missing documentation for {name}");
        query(
            "INSERT INTO sqlpage_functions (name, icon, description_md, return_type,
                 introduced_in_version, catalog_category, catalog_summary) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(name)
        .bind(function.icon)
        .bind(body)
        .bind(function.return_type)
        .bind(function.since)
        .bind(function.category)
        .bind(function.summary)
        .execute(&mut *db)
        .await
        .with_context(|| format!("Storing function {name}"))?;
        for (position, parameter) in (1_i64..).zip(function.parameters) {
            query(
                "INSERT INTO sqlpage_function_parameters
                    (\"function\", \"index\", name, description_md, type, optional)
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(name)
            .bind(position)
            .bind(&parameter.name)
            .bind(parameter.description.trim())
            .bind(parameter.r#type)
            .bind(!parameter.required)
            .execute(&mut *db)
            .await
            .with_context(|| format!("Storing argument {} for {name}", parameter.name))?;
        }
    }
    Ok(())
}
