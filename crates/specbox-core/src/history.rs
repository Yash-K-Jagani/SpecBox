use chrono::Utc;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;

use crate::error::{Result, SpecBoxError};
use crate::security::validate_safe_name;
use crate::store::Store;

#[derive(Debug, Clone, Serialize)]
pub struct RevisionInfo {
    pub id: String,
    pub timestamp: String,
    pub bytes: u64,
    pub preview: String,
}

fn rev_dir(store: &Store, kind: &str, name: &str) -> Result<PathBuf> {
    validate_safe_name(kind)?;
    validate_safe_name(name)?;
    Ok(store.root().join("history").join(kind).join(name))
}

/// Saves a lightweight timestamped revision of a single Skill, Rule, or Prompt.
pub fn save_resource_revision(
    store: &Store,
    kind: &str,
    name: &str,
    content: &str,
) -> Result<RevisionInfo> {
    let dir = rev_dir(store, kind, name)?;
    fs::create_dir_all(&dir)?;
    let ts = Utc::now();
    let id = ts.format("%Y%m%dT%H%M%S%.3fZ").to_string();
    let file = dir.join(format!("{id}.md"));
    fs::write(&file, content)?;

    // Keep at most 20 revisions per resource
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();
    files.sort();
    while files.len() > 20 {
        let old = files.remove(0);
        let _ = fs::remove_file(old);
    }

    Ok(RevisionInfo {
        id,
        timestamp: ts.to_rfc3339(),
        bytes: content.len() as u64,
        preview: content.chars().take(120).collect(),
    })
}

pub fn list_resource_revisions(
    store: &Store,
    kind: &str,
    name: &str,
) -> Result<Vec<RevisionInfo>> {
    let dir = rev_dir(store, kind, name)?;
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut items = Vec::new();
    for entry in fs::read_dir(&dir)?.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let content = fs::read_to_string(&path).unwrap_or_default();
        items.push(RevisionInfo {
            timestamp: id.clone(),
            id,
            bytes: content.len() as u64,
            preview: content.chars().take(120).collect(),
        });
    }
    items.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(items)
}

pub fn read_resource_revision(
    store: &Store,
    kind: &str,
    name: &str,
    rev_id: &str,
) -> Result<String> {
    validate_safe_name(rev_id)?;
    let path = rev_dir(store, kind, name)?.join(format!("{rev_id}.md"));
    if !path.exists() {
        return Err(SpecBoxError::NotFound(format!("revision '{rev_id}'")));
    }
    Ok(fs::read_to_string(path)?)
}
