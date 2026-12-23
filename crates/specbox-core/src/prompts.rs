use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use crate::error::{Result, SpecBoxError};
use crate::store::Store;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTemplate {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub body: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct PromptStore {
    #[serde(default)]
    prompts: Vec<PromptTemplate>,
}

fn prompts_path(store: &Store) -> PathBuf {
    store.root().join("prompts.toml")
}

pub fn load_prompts(store: &Store) -> Result<Vec<PromptTemplate>> {
    let path = prompts_path(store);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path)?;
    let parsed: PromptStore = toml::from_str(&raw)?;
    Ok(parsed.prompts)
}

pub fn save_prompt(store: &Store, prompt: PromptTemplate) -> Result<()> {
    let mut prompts = load_prompts(store)?;
    if let Some(existing) = prompts.iter_mut().find(|p| p.id == prompt.id) {
        *existing = prompt;
    } else {
        prompts.push(prompt);
    }
    fs::write(prompts_path(store), toml::to_string_pretty(&PromptStore { prompts })?)?;
    Ok(())
}

pub fn remove_prompt(store: &Store, id: &str) -> Result<()> {
    let mut prompts = load_prompts(store)?;
    let before = prompts.len();
    prompts.retain(|p| p.id != id);
    if prompts.len() == before {
        return Err(SpecBoxError::NotFound(format!("prompt '{id}'")));
    }
    fs::write(prompts_path(store), toml::to_string_pretty(&PromptStore { prompts })?)?;
    Ok(())
}

/// Renders a `PromptTemplate` replacing `{{key}}` variables from `vars`.
pub fn render_prompt(body: &str, vars: &BTreeMap<String, String>) -> String {
    let mut out = body.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("{{{{{k}}}}}"), v);
    }
    out
}
