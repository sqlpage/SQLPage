use super::content::markdown_pages;
use anyhow::{Context, Result, ensure};
use chrono::NaiveDate;
use serde::Deserialize;
use sqlx::{query::query, sqlite::SqliteConnection};
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Post {
    title: String,
    date: String,
    icon: String,
    summary: String,
    external_url: Option<String>,
}

pub(super) async fn insert(db: &mut SqliteConnection, site: &Path) -> Result<()> {
    for (path, post, body) in markdown_pages::<Post>(&site.join("sqlpage/content/blog"))? {
        let date = NaiveDate::parse_from_str(&post.date, "%Y-%m-%d")
            .with_context(|| format!("Invalid publication date in {}", path.display()))?;
        ensure!(
            !body.is_empty()
                || post
                    .external_url
                    .as_ref()
                    .is_some_and(|url| !url.is_empty()),
            "Expected article text or an external URL in {}",
            path.display()
        );
        query(
            "INSERT INTO blog_posts (title, created_at, icon, description, external_url, content)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(post.title)
        .bind(date)
        .bind(post.icon)
        .bind(post.summary)
        .bind(post.external_url)
        .bind((!body.is_empty()).then_some(body))
        .execute(&mut *db)
        .await
        .with_context(|| format!("Storing blog post {}", path.display()))?;
    }
    Ok(())
}
