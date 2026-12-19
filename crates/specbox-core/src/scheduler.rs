use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::ci::run_ci_gate;
use crate::error::{Result, SpecBoxError};
use crate::evals::run_eval_suite;
use crate::store::Store;
use crate::sync::{check_drift, sync_all};
use crate::workflows::run_workflow_by_id;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledJob {
    pub id: String,
    pub name: String,
    /// `eval`, `ci`, `drift`, `sync`, or `workflow`
    pub action: String,
    pub target: Option<String>,
    pub interval_mins: u64,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub last_run: Option<String>,
    pub last_status: Option<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ScheduleStore {
    #[serde(default)]
    jobs: Vec<ScheduledJob>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduleRunResult {
    pub id: String,
    pub ok: bool,
    pub detail: String,
    pub ran_at: String,
}

fn schedules_path(store: &Store) -> PathBuf {
    store.root().join("schedules.toml")
}

pub fn load_schedules(store: &Store) -> Result<Vec<ScheduledJob>> {
    let path = schedules_path(store);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path)?;
    let parsed: ScheduleStore = toml::from_str(&raw)?;
    Ok(parsed.jobs)
}

pub fn save_schedule(store: &Store, job: ScheduledJob) -> Result<()> {
    let mut jobs = load_schedules(store)?;
    if let Some(existing) = jobs.iter_mut().find(|j| j.id == job.id) {
        *existing = job;
    } else {
        jobs.push(job);
    }
    fs::write(schedules_path(store), toml::to_string_pretty(&ScheduleStore { jobs })?)?;
    Ok(())
}

pub fn remove_schedule(store: &Store, id: &str) -> Result<()> {
    let mut jobs = load_schedules(store)?;
    let before = jobs.len();
    jobs.retain(|j| j.id != id);
    if jobs.len() == before {
        return Err(SpecBoxError::NotFound(format!("schedule '{id}'")));
    }
    fs::write(schedules_path(store), toml::to_string_pretty(&ScheduleStore { jobs })?)?;
    Ok(())
}

pub fn run_schedule_now(
    store: &Store,
    home_dir: &std::path::Path,
    id: &str,
) -> Result<ScheduleRunResult> {
    let mut jobs = load_schedules(store)?;
    let job = jobs
        .iter_mut()
        .find(|j| j.id == id)
        .ok_or_else(|| SpecBoxError::NotFound(format!("schedule '{id}'")))?;

    let (ok, detail) = match job.action.as_str() {
        "eval" => {
            let res = run_eval_suite(store)?;
            let passed = res.iter().filter(|r| r.passed).count();
            (passed == res.len(), format!("Evals: {passed}/{} passed", res.len()))
        }
        "ci" => {
            let rep = run_ci_gate(store, None, None, false, false)?;
            (rep.passed, format!("CI gate: {} findings, ~{} tokens", rep.security_findings, rep.total_tokens))
        }
        "drift" => {
            let drifted = check_drift(store)?;
            (drifted.is_empty(), format!("Drift: {} modified file(s)", drifted.len()))
        }
        "sync" => {
            let rep = sync_all(store, home_dir, None, false, None)?;
            (true, format!("Synced {} target(s)", rep.targets.len()))
        }
        "workflow" => {
            let wf_id = job.target.as_deref().unwrap_or("");
            let res = run_workflow_by_id(store, wf_id)?;
            (res.ok, format!("Workflow '{}' ({}ms)", res.name, res.total_duration_ms))
        }
        other => (false, format!("Unknown schedule action '{other}'")),
    };

    let ran_at = Utc::now().to_rfc3339();
    job.last_run = Some(ran_at.clone());
    job.last_status = Some(if ok { format!("ok: {detail}") } else { format!("fail: {detail}") });
    fs::write(schedules_path(store), toml::to_string_pretty(&ScheduleStore { jobs })?)?;

    Ok(ScheduleRunResult {
        id: id.to_string(),
        ok,
        detail,
        ran_at,
    })
}

/// Checks all enabled scheduled jobs and executes any whose `interval_mins` has elapsed.
pub fn run_due_schedules(store: &Store, home_dir: &std::path::Path) -> Result<Vec<ScheduleRunResult>> {
    let jobs = load_schedules(store)?;
    let now = Utc::now();
    let mut results = Vec::new();
    for j in jobs.into_iter().filter(|j| j.enabled) {
        let is_due = match j.last_run.as_deref().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()) {
            Some(last) => {
                let elapsed = now.signed_duration_since(last.with_timezone(&Utc)).num_minutes();
                elapsed >= j.interval_mins as i64
            }
            None => true,
        };
        if is_due {
            if let Ok(res) = run_schedule_now(store, home_dir, &j.id) {
                results.push(res);
            }
        }
    }
    Ok(results)
}
