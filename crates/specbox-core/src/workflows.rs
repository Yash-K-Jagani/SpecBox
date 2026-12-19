use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

use crate::error::{Result, SpecBoxError};
use crate::proxy::call_mcp_tool;
use crate::store::Store;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStep {
    pub mcp: String,
    pub tool: String,
    #[serde(default)]
    pub arguments: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolWorkflow {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub steps: Vec<WorkflowStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct WorkflowStore {
    #[serde(default)]
    workflows: Vec<ToolWorkflow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowStepResult {
    pub step_index: usize,
    pub mcp: String,
    pub tool: String,
    pub ok: bool,
    pub duration_ms: u64,
    pub output: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowRunResult {
    pub id: String,
    pub name: String,
    pub ok: bool,
    pub total_duration_ms: u64,
    pub steps: Vec<WorkflowStepResult>,
    pub final_output: String,
}

fn workflows_path(store: &Store) -> PathBuf {
    store.root().join("workflows.toml")
}

pub fn load_workflows(store: &Store) -> Result<Vec<ToolWorkflow>> {
    let path = workflows_path(store);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path)?;
    let parsed: WorkflowStore = toml::from_str(&raw)?;
    Ok(parsed.workflows)
}

pub fn save_workflow(store: &Store, wf: ToolWorkflow) -> Result<()> {
    let mut workflows = load_workflows(store)?;
    if let Some(existing) = workflows.iter_mut().find(|w| w.id == wf.id) {
        *existing = wf;
    } else {
        workflows.push(wf);
    }
    fs::write(
        workflows_path(store),
        toml::to_string_pretty(&WorkflowStore { workflows })?,
    )?;
    Ok(())
}

pub fn remove_workflow(store: &Store, id: &str) -> Result<()> {
    let mut workflows = load_workflows(store)?;
    let before = workflows.len();
    workflows.retain(|w| w.id != id);
    if workflows.len() == before {
        return Err(SpecBoxError::NotFound(format!("workflow '{id}'")));
    }
    fs::write(
        workflows_path(store),
        toml::to_string_pretty(&WorkflowStore { workflows })?,
    )?;
    Ok(())
}

fn substitute_prev(val: &Value, prev: &str) -> Value {
    match val {
        Value::String(s) => Value::String(s.replace("{{prev}}", prev)),
        Value::Array(arr) => Value::Array(arr.iter().map(|v| substitute_prev(v, prev)).collect()),
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, v) in map {
                out.insert(k.clone(), substitute_prev(v, prev));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

pub fn run_workflow_by_id(store: &Store, id: &str) -> Result<WorkflowRunResult> {
    let workflows = load_workflows(store)?;
    let wf = workflows
        .into_iter()
        .find(|w| w.id == id)
        .ok_or_else(|| SpecBoxError::NotFound(format!("workflow '{id}'")))?;

    let mut prev_output = String::new();
    let mut step_results = Vec::new();
    let mut total_ms = 0u64;
    let mut all_ok = true;

    for (idx, step) in wf.steps.iter().enumerate() {
        let args = substitute_prev(&step.arguments, &prev_output);
        let res = call_mcp_tool(store, &step.mcp, &step.tool, args, "workflow")?;
        total_ms += res.duration_ms;
        prev_output = res.raw_text.clone();
        if !res.ok {
            all_ok = false;
        }
        step_results.push(WorkflowStepResult {
            step_index: idx,
            mcp: step.mcp.clone(),
            tool: step.tool.clone(),
            ok: res.ok,
            duration_ms: res.duration_ms,
            output: res.raw_text,
        });
        if !all_ok {
            break;
        }
    }

    Ok(WorkflowRunResult {
        id: wf.id,
        name: wf.name,
        ok: all_ok,
        total_duration_ms: total_ms,
        steps: step_results,
        final_output: prev_output,
    })
}
