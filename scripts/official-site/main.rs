mod configuration;
mod parameters;

mod blog;

use anyhow::{Context, Result, ensure};
use markdown::{ParseOptions, mdast::Node};
use parameters::Document;
use sqlx::connection::{ConnectOptions, Connection};
use sqlx::executor::Executor;
use sqlx::migrate::Migrator;
use sqlx::query::query;
use sqlx::query_as::query_as;
use sqlx::query_scalar::query_scalar;
use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

mod content;
mod directories;

const COMPONENTS: &str = "reference/components";

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let site = root.join("examples/official-site");
    let target = root.join("target");
    fs::create_dir_all(&target)?;
    let staging = tempfile::tempdir_in(&target)?;
    let output = staging.path().join("next");
    fs::create_dir_all(output.join("sqlpage"))?;
    fs::copy(
        root.join("configuration.md"),
        output.join("configuration.md"),
    )?;
    let mut db = SqliteConnectOptions::new()
        .filename(output.join("sqlpage/sqlpage.db"))
        .create_if_missing(true)
        .connect()
        .await?;
    Migrator::new(site.join("sqlpage/migrations"))
        .await?
        .run(&mut db)
        .await?;
    let mut tx = db.begin().await?;
    blog::insert(&mut tx, &site).await?;

    for entry in fs::read_dir(root.join("sqlpage/templates"))? {
        let path = entry?.path();
        let Some(name) = basename(&path)?.strip_suffix(".handlebars") else {
            continue;
        };
        let public = !matches!(name, "default" | "error" | "shell-empty");
        let doc = parameters::template(name, &read(&path)?, public)
            .with_context(|| path.display().to_string())?;
        if public {
            store_doc(&mut tx, name, doc)
                .await
                .with_context(|| path.display().to_string())?;
        }
    }
    functions::insert(&mut tx, &site).await?;
    let example_count = stage_site(&site, &output, &mut tx).await?;
    directories::insert(&mut tx, &site, &root.join("examples")).await?;
    // Publish the exact sample schema and rows used by the copyable reference queries.
    let migrations = site.join("sqlpage/migrations");
    let sample_data = [
        read(&migrations.join("78_landing_demos.sql"))?,
        read(&migrations.join("84_component_examples.sql"))?,
    ]
    .join("\n");
    fs::write(
        output.join("examples/reference/sample-data.sql.txt"),
        sample_data,
    )?;
    let missing: Option<String> =
        query_scalar("SELECT group_concat(name, ', ') FROM component WHERE description = ''")
            .fetch_one(&mut *tx)
            .await?;
    if let Some(names) = missing {
        anyhow::bail!("Missing component documentation for {names}");
    }
    configuration::insert(&mut tx).await?;
    tx.execute(read(&site.join("reference/search-index.sql"))?.as_str())
        .await
        .context("Building the documentation search index")?;
    verify_examples(&mut tx, &output, example_count).await?;
    tx.commit().await?;
    db.close().await?;

    let published = target.join("official-site");
    let previous = staging.path().join("previous");
    match fs::rename(&published, &previous) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => return Err(err.into()),
        _ => {}
    }
    if let Err(err) = fs::rename(output, &published) {
        if !published.exists() && previous.exists() {
            fs::rename(previous, &published)?;
        }
        return Err(err.into());
    }
    println!("Prepared {}", published.display());
    Ok(())
}

#[test]
fn builds_official_site() -> Result<()> {
    main()
}

async fn stage_site(source: &Path, output: &Path, db: &mut SqliteConnection) -> Result<usize> {
    let mut example_count = 0;
    let excluded = [
        "README.md",
        "docker-compose.yml",
        "test.hurl",
        "reference/search-index.sql",
        "sqlpage/migrations",
        "sqlpage/https",
        "sqlpage/sqlpage.db",
        "sqlpage/sqlpage.db-wal",
        "sqlpage/sqlpage.db-shm",
        "sqlpage/sqlpage.db-journal",
    ];
    let entries = WalkDir::new(source)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| {
            let relative = entry.path().strip_prefix(source).unwrap();
            !excluded.iter().any(|name| relative == Path::new(name))
        });
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let relative = path.strip_prefix(source)?;
        let destination = output.join(relative);
        if entry.file_type().is_dir() {
            fs::create_dir_all(destination)?;
        } else if let Ok(example) = relative.strip_prefix(COMPONENTS) {
            let name = example
                .parent()
                .and_then(Path::to_str)
                .context("Expected a component directory")?;
            let file = basename(example)?;
            let text = read(path)?;
            if file == "README.md" {
                let doc =
                    parameters::document(&text).with_context(|| path.display().to_string())?;
                store_doc(db, name, doc).await
            } else {
                example_count += 1;
                store_example(db, &destination, name, file, &text).await
            }
            .with_context(|| path.display().to_string())?;
        } else {
            fs::copy(path, destination).with_context(|| path.display().to_string())?;
        }
    }
    Ok(example_count)
}

mod functions;

async fn verify_examples(db: &mut SqliteConnection, output: &Path, expected: usize) -> Result<()> {
    let indexed: Vec<(Option<String>, Option<String>)> = query_as(
        "SELECT e.path, e.source FROM example e JOIN documentation_fts f
         ON f.page = '/component.sql?component=' || e.component AND f.fragment = 'example-' || e.number
         GROUP BY e.component, e.number HAVING count(*) = 1
         AND f.title = e.title AND f.description = e.description AND f.example_source IS e.source",
    )
    .fetch_all(db)
    .await?;
    ensure!(
        indexed.len() == expected,
        "Expected {expected} indexed examples, found {}",
        indexed.len()
    );
    for (path, sql) in indexed.into_iter().filter_map(|(path, sql)| path.zip(sql)) {
        ensure!(
            fs::read_to_string(output.join(&path))? == sql,
            "Published SQL differs from the indexed source for {path}"
        );
    }
    Ok(())
}

fn basename(path: &Path) -> Result<&str> {
    path.file_name()
        .and_then(std::ffi::OsStr::to_str)
        .with_context(|| format!("Expected a UTF-8 filename in {}", path.display()))
}

fn read(path: &Path) -> Result<String> {
    Ok(fs::read_to_string(path)
        .with_context(|| path.display().to_string())?
        .replace("\r\n", "\n"))
}

async fn store_doc(db: &mut SqliteConnection, name: &str, doc: Document) -> Result<()> {
    let updated = query(
        "UPDATE component SET description = ?, catalog_summary = ? WHERE name = ? AND description = ''",
    )
    .bind(doc.overview)
    .bind(doc.summary)
    .bind(name)
    .execute(&mut *db)
    .await?;
    ensure!(
        updated.rows_affected() == 1,
        "Unknown or already documented component {name}"
    );
    for field in doc.fields {
        query(
            "INSERT INTO parameter (component, top_level, name, type, optional, description_md)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(name)
        .bind(field.scope == parameters::Scope::Top)
        .bind(&field.name)
        .bind(field.kind)
        .bind(field.optional)
        .bind(field.description)
        .execute(&mut *db)
        .await
        .with_context(|| format!("Invalid parameter {name}.{}", field.name))?;
    }
    Ok(())
}

async fn store_example(
    db: &mut SqliteConnection,
    destination: &Path,
    name: &str,
    file: &str,
    text: &str,
) -> Result<()> {
    static FILENAME: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^([0-9]{2,})-[a-z0-9]+(?:-[a-z0-9]+)*\.(.+)$").unwrap()
    });
    let (_, [digits, extension]) = FILENAME
        .captures(file)
        .context("Expected a numbered filename such as 01-basic-list.sql")?
        .extract();
    let number: i64 = digits.parse()?;
    let (title, description, source) = match extension {
        "md" => {
            let tree =
                markdown::to_mdast(text, &ParseOptions::gfm()).map_err(anyhow::Error::msg)?;
            let title = tree
                .children()
                .and_then(|nodes| nodes.first())
                .context("Missing walkthrough title")?;
            ensure!(
                matches!(title, Node::Heading(h) if h.depth == 1),
                "Expected a level-one Markdown title"
            );
            let body = text[title.position().unwrap().end.offset..].trim();
            ensure!(!body.is_empty(), "Expected a walkthrough below the title");
            (title.to_string(), body, None)
        }
        "sql" | "standalone.sql" => {
            let (header, body) = text
                .strip_prefix("/*")
                .and_then(|s| s.split_once("*/"))
                .context("Expected a leading SQL title comment")?;
            let (title, description) = header
                .trim()
                .split_once('\n')
                .unwrap_or((header.trim(), ""));
            ensure!(
                !title.is_empty() && !body.trim().is_empty(),
                "Expected a title and SQL body"
            );
            (
                title.to_owned(),
                description.trim(),
                Some(body.strip_prefix('\n').unwrap_or(body)),
            )
        }
        _ => anyhow::bail!("Unknown example extension .{extension}"),
    };
    let path = source.map(|_| format!("{COMPONENTS}/{name}/{file}"));
    if let Some(sql) = source {
        fs::write(destination, sql)?;
    }
    query(
        "INSERT INTO example (component, number, title, description, path, source)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(name)
    .bind(number)
    .bind(title)
    .bind(description)
    .bind(path)
    .bind(source)
    .execute(db)
    .await?;
    Ok(())
}
