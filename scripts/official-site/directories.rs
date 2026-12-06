use anyhow::{Context, Result, ensure};
use config::{Config, File, FileFormat};
use serde::{Deserialize, de::DeserializeOwned};
use sqlx::{query::query, sqlite::SqliteConnection};
use std::{collections::HashSet, fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Guide {
    title: String,
    link: String,
    description: String,
    sort_order: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    title: String,
    folder: String,
    db_engine: Option<String>,
    description: String,
}

pub(super) async fn insert(db: &mut SqliteConnection, site: &Path, examples: &Path) -> Result<()> {
    let content = site.join("sqlpage/content");
    for guide in entries::<Guide>(&content.join("guides.yaml"))? {
        query("INSERT INTO guide (title, link, description, sort_order) VALUES (?, ?, ?, ?)")
            .bind(guide.title)
            .bind(&guide.link)
            .bind(guide.description)
            .bind(guide.sort_order)
            .execute(&mut *db)
            .await
            .with_context(|| format!("Storing guide {}", guide.link))?;
    }

    let mut folders = HashSet::new();
    for entry in fs::read_dir(examples)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            folders.insert(entry.file_name());
        }
    }
    for project in entries::<Project>(&content.join("projects.yaml"))? {
        ensure!(
            folders.contains(std::ffi::OsStr::new(&project.folder)),
            "Example project {:?} does not match a directory in {}",
            project.folder,
            examples.display()
        );
        query(
            "INSERT INTO example_cards (title, folder, db_engine, description) VALUES (?, ?, ?, ?)",
        )
        .bind(project.title)
        .bind(&project.folder)
        .bind(project.db_engine)
        .bind(project.description)
        .execute(&mut *db)
        .await
        .with_context(|| format!("Storing example project {}", project.folder))?;
    }
    Ok(())
}

fn entries<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    let text = super::read(path)?;
    Config::builder()
        .add_source(File::from_str(&text, FileFormat::Yaml))
        .build()
        .with_context(|| path.display().to_string())?
        .get("entries")
        .with_context(|| path.display().to_string())
}
