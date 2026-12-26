use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::error::Result;
use crate::secrets::{sha256, to_hex};
use crate::store::Store;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillIntegrityEntry {
    pub name: String,
    pub sha256: String,
    pub pinned_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct SkillLockFile {
    #[serde(default)]
    skills: BTreeMap<String, SkillIntegrityEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SkillIntegrityStatus {
    pub name: String,
    /// `ok`, `modified`, `unpinned`, or `missing`
    pub status: String,
    pub expected_sha256: Option<String>,
    pub actual_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SkillIntegrityReport {
    pub ok_count: usize,
    pub modified_count: usize,
    pub unpinned_count: usize,
    pub missing_count: usize,
    pub items: Vec<SkillIntegrityStatus>,
}

fn lock_path(store: &Store) -> PathBuf {
    store.root().join("skills_lock.toml")
}

fn load_lock(store: &Store) -> Result<SkillLockFile> {
    let p = lock_path(store);
    if !p.exists() {
        return Ok(SkillLockFile::default());
    }
    let raw = fs::read_to_string(p)?;
    Ok(toml::from_str(&raw)?)
}

fn save_lock(store: &Store, lock: &SkillLockFile) -> Result<()> {
    let tmp = lock_path(store).with_extension("toml.tmp");
    let raw = toml::to_string_pretty(lock)?;
    fs::write(&tmp, raw)?;
    if let Err(e) = fs::rename(&tmp, lock_path(store)) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

/// Computes a deterministic SHA-256 digest over all files inside `dir`,
/// skipping `.git`, `node_modules`, and `target` directories.
pub fn hash_skill_dir(dir: &Path) -> Result<String> {
    let mut files: Vec<(String, PathBuf)> = WalkDir::new(dir)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            !matches!(name.as_ref(), ".git" | "node_modules" | "target")
        })
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            let rel = e.path().strip_prefix(dir).ok()?;
            Some((rel.to_string_lossy().replace('\\', "/"), e.path().to_path_buf()))
        })
        .collect();
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut hasher_input = Vec::new();
    for (rel, full) in files {
        hasher_input.extend_from_slice(rel.as_bytes());
        hasher_input.push(0);
        let bytes = fs::read(full)?;
        hasher_input.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
        hasher_input.extend_from_slice(&bytes);
        hasher_input.push(0xff);
    }
    Ok(to_hex(&sha256(&hasher_input)))
}

/// Records the current SHA-256 digest of every installed skill in `skills_lock.toml`.
pub fn pin_all_skills(store: &Store) -> Result<usize> {
    let skills = store.list_skills()?;
    let now = Utc::now().to_rfc3339();
    let mut lock = SkillLockFile::default();
    for s in &skills {
        let digest = hash_skill_dir(&s.path)?;
        lock.skills.insert(
            s.name.clone(),
            SkillIntegrityEntry {
                name: s.name.clone(),
                sha256: digest,
                pinned_at: now.clone(),
            },
        );
    }
    save_lock(store, &lock)?;
    Ok(skills.len())
}

/// Verifies every installed and pinned skill against `skills_lock.toml`.
pub fn verify_skill_integrity(store: &Store) -> Result<SkillIntegrityReport> {
    let lock = load_lock(store)?;
    let skills = store.list_skills()?;
    let mut seen: BTreeMap<String, PathBuf> = BTreeMap::new();
    for s in skills {
        seen.insert(s.name, s.path);
    }

    let mut items = Vec::new();
    let mut ok_count = 0usize;
    let mut modified_count = 0usize;
    let mut unpinned_count = 0usize;
    let mut missing_count = 0usize;

    for (name, path) in &seen {
        let actual = hash_skill_dir(path)?;
        match lock.skills.get(name) {
            Some(entry) if entry.sha256 == actual => {
                ok_count += 1;
                items.push(SkillIntegrityStatus {
                    name: name.clone(),
                    status: "ok".into(),
                    expected_sha256: Some(entry.sha256.clone()),
                    actual_sha256: Some(actual),
                });
            }
            Some(entry) => {
                modified_count += 1;
                items.push(SkillIntegrityStatus {
                    name: name.clone(),
                    status: "modified".into(),
                    expected_sha256: Some(entry.sha256.clone()),
                    actual_sha256: Some(actual),
                });
            }
            None => {
                unpinned_count += 1;
                items.push(SkillIntegrityStatus {
                    name: name.clone(),
                    status: "unpinned".into(),
                    expected_sha256: None,
                    actual_sha256: Some(actual),
                });
            }
        }
    }

    for (name, entry) in &lock.skills {
        if !seen.contains_key(name) {
            missing_count += 1;
            items.push(SkillIntegrityStatus {
                name: name.clone(),
                status: "missing".into(),
                expected_sha256: Some(entry.sha256.clone()),
                actual_sha256: None,
            });
        }
    }

    Ok(SkillIntegrityReport {
        ok_count,
        modified_count,
        unpinned_count,
        missing_count,
        items,
    })
}
