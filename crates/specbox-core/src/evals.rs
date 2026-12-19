use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

use crate::error::{Result, SpecBoxError};
use crate::proxy::call_mcp_tool;
use crate::store::Store;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalCase {
    pub id: String,
    pub name: String,
    pub mcp: String,
    pub tool: String,
    #[serde(default)]
    pub arguments: Value,
    #[serde(default = "default_true")]
    pub expect_ok: bool,
    pub expect_contains: Option<String>,
    pub max_latency_ms: Option<u64>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EvalStore {
    #[serde(default)]
    pub evals: Vec<EvalCase>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EvalResult {
    pub id: String,
    pub name: String,
    pub passed: bool,
    pub duration_ms: u64,
    pub detail: String,
}

fn evals_path(store: &Store) -> PathBuf {
    store.root().join("evals.toml")
}

pub fn load_evals(store: &Store) -> Result<Vec<EvalCase>> {
    let path = evals_path(store);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path)?;
    let parsed: EvalStore = toml::from_str(&raw)?;
    Ok(parsed.evals)
}

pub fn save_eval(store: &Store, case: EvalCase) -> Result<()> {
    let mut evals = load_evals(store)?;
    if let Some(existing) = evals.iter_mut().find(|e| e.id == case.id) {
        *existing = case;
    } else {
        evals.push(case);
    }
    fs::write(evals_path(store), toml::to_string_pretty(&EvalStore { evals })?)?;
    Ok(())
}

pub fn remove_eval(store: &Store, id: &str) -> Result<()> {
    let mut evals = load_evals(store)?;
    let before = evals.len();
    evals.retain(|e| e.id != id);
    if evals.len() == before {
        return Err(SpecBoxError::NotFound(format!("eval '{id}'")));
    }
    fs::write(evals_path(store), toml::to_string_pretty(&EvalStore { evals })?)?;
    Ok(())
}

pub fn run_eval_suite(store: &Store) -> Result<Vec<EvalResult>> {
    let evals = load_evals(store)?;
    let mut results = Vec::with_capacity(evals.len());

    for ev in evals {
        match call_mcp_tool(store, &ev.mcp, &ev.tool, ev.arguments.clone(), "eval") {
            Ok(res) => {
                let mut failures = Vec::new();
                if res.ok != ev.expect_ok {
                    failures.push(format!("expected ok={}, got ok={}", ev.expect_ok, res.ok));
                }
                if let Some(needle) = ev.expect_contains.as_deref().filter(|s| !s.is_empty()) {
                    if !res.raw_text.contains(needle) {
                        failures.push(format!("output missing '{needle}'"));
                    }
                }
                if let Some(max_ms) = ev.max_latency_ms {
                    if res.duration_ms > max_ms {
                        failures.push(format!("latency {}ms > max {}ms", res.duration_ms, max_ms));
                    }
                }
                let passed = failures.is_empty();
                results.push(EvalResult {
                    id: ev.id,
                    name: ev.name,
                    passed,
                    duration_ms: res.duration_ms,
                    detail: if passed {
                        format!("Passed in {}ms", res.duration_ms)
                    } else {
                        failures.join("; ")
                    },
                });
            }
            Err(e) => results.push(EvalResult {
                id: ev.id,
                name: ev.name,
                passed: false,
                duration_ms: 0,
                detail: e.to_string(),
            }),
        }
    }

    Ok(results)
}
