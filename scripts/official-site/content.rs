use anyhow::{Context, Result, ensure};
use config::{Config, File, FileFormat};
use serde::de::DeserializeOwned;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub(super) fn markdown_pages<T: DeserializeOwned>(
    directory: &Path,
) -> Result<Vec<(PathBuf, T, String)>> {
    let mut pages = Vec::new();
    for entry in WalkDir::new(directory)
        .min_depth(1)
        .max_depth(1)
        .sort_by_file_name()
    {
        let entry = entry?;
        let path = entry.into_path();
        if path.extension().and_then(std::ffi::OsStr::to_str) != Some("md") {
            continue;
        }
        let (metadata, body) = read_page(&path).with_context(|| path.display().to_string())?;
        pages.push((path, metadata, body));
    }
    ensure!(
        !pages.is_empty(),
        "No Markdown pages in {}",
        directory.display()
    );
    Ok(pages)
}

fn read_page<T: DeserializeOwned>(path: &Path) -> Result<(T, String)> {
    let text = super::read(path)?;
    let (metadata, body) = text
        .strip_prefix("---\n")
        .and_then(|text| text.split_once("\n---\n"))
        .context("Expected YAML front matter delimited by ---")?;
    let metadata = Config::builder()
        .add_source(File::from_str(metadata, FileFormat::Yaml))
        .build()?
        .try_deserialize()?;
    Ok((metadata, body.trim().to_owned()))
}
