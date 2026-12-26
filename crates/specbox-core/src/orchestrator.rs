use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static TASK_SEQ: AtomicU64 = AtomicU64::new(0);
static CANCEL_RUNS: AtomicBool = AtomicBool::new(false);

pub fn request_cancel_runs() {
    CANCEL_RUNS.store(true, Ordering::SeqCst);
}

pub fn clear_cancel_runs() {
    CANCEL_RUNS.store(false, Ordering::SeqCst);
}

pub fn is_cancel_requested() -> bool {
    CANCEL_RUNS.load(Ordering::SeqCst)
}

fn next_task_id() -> String {
    let seq = TASK_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("task-{}-{seq}", Utc::now().timestamp_millis())
}

fn write_atomic(path: &Path, content: &str) -> Result<()> {
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, content)?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

use crate::agent_runner::{run_agent_prompt, AgentRunRequest};
use crate::error::{Result, SpecBoxError};
use crate::router::run_routed_prompt;
use crate::store::Store;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManagedAgent {
    pub id: String,
    pub name: String,
    pub role: String,
    pub provider: String,
    pub model: String,
    pub endpoint: Option<String>,
    pub api_key_secret: Option<String>,
    pub system_prompt: String,
    #[serde(default = "default_turns")]
    pub max_turns: usize,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Optional least-privilege MCP allowlist (empty = inherit active profile).
    #[serde(default)]
    pub allowed_mcps: Vec<String>,
    /// Optional per-agent token budget cap.
    #[serde(default)]
    pub max_budget_tokens: Option<usize>,
}

fn default_turns() -> usize {
    4
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ManagedAgentStore {
    #[serde(default)]
    agents: Vec<ManagedAgent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum TaskStatus {
    Queued,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTask {
    pub id: String,
    pub title: String,
    pub prompt: String,
    pub agent_id: Option<String>,
    pub status: TaskStatus,
    pub output: Option<String>,
    #[serde(default)]
    pub tool_calls_made: Vec<String>,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub attempts: u32,
    #[serde(default)]
    pub stop_reason: Option<String>,
    #[serde(default)]
    pub depends_on: Vec<String>,
    pub created_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct AgentTaskStore {
    #[serde(default)]
    tasks: Vec<AgentTask>,
}

fn agents_path(store: &Store) -> PathBuf {
    store.root().join("managed_agents.toml")
}

fn tasks_path(store: &Store) -> PathBuf {
    store.root().join("tasks.toml")
}

fn default_managed_agents() -> Vec<ManagedAgent> {
    vec![
        ManagedAgent {
            id: "architect".into(),
            name: "Architect".into(),
            role: "System Designer & Planner".into(),
            provider: "ollama".into(),
            model: "llama3.2".into(),
            endpoint: None,
            api_key_secret: None,
            system_prompt: "You are a principal software architect. Produce clear, minimal, step-by-step plans with concrete tradeoffs.".into(),
            max_turns: 4,
            enabled: true,
            allowed_mcps: Vec::new(),
            max_budget_tokens: None,
        },
        ManagedAgent {
            id: "reviewer".into(),
            name: "Code Reviewer".into(),
            role: "Security & Quality Reviewer".into(),
            provider: "ollama".into(),
            model: "llama3.2".into(),
            endpoint: None,
            api_key_secret: None,
            system_prompt: "You are a thorough code and security reviewer. Flag bugs, security risks, edge cases, and unnecessary complexity.".into(),
            max_turns: 4,
            enabled: true,
            allowed_mcps: Vec::new(),
            max_budget_tokens: None,
        },
        ManagedAgent {
            id: "debugger".into(),
            name: "Debugger".into(),
            role: "Root-Cause Analyst".into(),
            provider: "ollama".into(),
            model: "llama3.2".into(),
            endpoint: None,
            api_key_secret: None,
            system_prompt: "You diagnose bugs systematically: isolate root cause, verify assumptions, and propose the smallest reliable fix.".into(),
            max_turns: 5,
            enabled: true,
            allowed_mcps: Vec::new(),
            max_budget_tokens: None,
        },
    ]
}

pub fn load_managed_agents(store: &Store) -> Result<Vec<ManagedAgent>> {
    let path = agents_path(store);
    if !path.exists() {
        return Ok(default_managed_agents());
    }
    let raw = fs::read_to_string(path)?;
    let parsed: ManagedAgentStore = toml::from_str(&raw)?;
    Ok(if parsed.agents.is_empty() {
        default_managed_agents()
    } else {
        parsed.agents
    })
}

pub fn save_managed_agent(store: &Store, agent: ManagedAgent) -> Result<()> {
    let mut agents = load_managed_agents(store)?;
    if let Some(existing) = agents.iter_mut().find(|a| a.id == agent.id) {
        *existing = agent;
    } else {
        agents.push(agent);
    }
    write_atomic(
        &agents_path(store),
        &toml::to_string_pretty(&ManagedAgentStore { agents })?,
    )?;
    Ok(())
}

pub fn remove_managed_agent(store: &Store, id: &str) -> Result<()> {
    let mut agents = load_managed_agents(store)?;
    let before = agents.len();
    agents.retain(|a| a.id != id);
    if agents.len() == before {
        return Err(SpecBoxError::NotFound(format!("managed agent '{id}'")));
    }
    write_atomic(
        &agents_path(store),
        &toml::to_string_pretty(&ManagedAgentStore { agents })?,
    )?;
    Ok(())
}

pub fn load_agent_tasks(store: &Store) -> Result<Vec<AgentTask>> {
    let path = tasks_path(store);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path)?;
    let parsed: AgentTaskStore = toml::from_str(&raw)?;
    Ok(parsed.tasks)
}

fn save_all_tasks(store: &Store, tasks: &[AgentTask]) -> Result<()> {
    write_atomic(
        &tasks_path(store),
        &toml::to_string_pretty(&AgentTaskStore {
            tasks: tasks.to_vec(),
        })?,
    )?;
    Ok(())
}

pub fn create_agent_task(
    store: &Store,
    title: String,
    prompt: String,
    agent_id: Option<String>,
) -> Result<AgentTask> {
    create_agent_task_with_deps(store, title, prompt, agent_id, Vec::new())
}

pub fn create_agent_task_with_deps(
    store: &Store,
    title: String,
    prompt: String,
    agent_id: Option<String>,
    depends_on: Vec<String>,
) -> Result<AgentTask> {
    let mut tasks = load_agent_tasks(store)?;
    let task = AgentTask {
        id: next_task_id(),
        title,
        prompt,
        agent_id,
        status: TaskStatus::Queued,
        output: None,
        tool_calls_made: Vec::new(),
        duration_ms: 0,
        attempts: 0,
        stop_reason: None,
        depends_on,
        created_at: Utc::now().to_rfc3339(),
        completed_at: None,
    };
    tasks.insert(0, task.clone());
    save_all_tasks(store, &tasks)?;
    Ok(task)
}

/// Returns `true` when every task ID in `task.depends_on` exists and is `Completed`.
pub fn task_dependencies_ready(task: &AgentTask, all_tasks: &[AgentTask]) -> bool {
    task.depends_on.iter().all(|dep_id| {
        all_tasks
            .iter()
            .any(|t| t.id == *dep_id && t.status == TaskStatus::Completed)
    })
}

pub fn remove_agent_task(store: &Store, id: &str) -> Result<()> {
    let mut tasks = load_agent_tasks(store)?;
    let before = tasks.len();
    tasks.retain(|t| t.id != id);
    if tasks.len() == before {
        return Err(SpecBoxError::NotFound(format!("agent task '{id}'")));
    }
    save_all_tasks(store, &tasks)?;
    Ok(())
}

/// Executes a queued/failed task via its assigned `ManagedAgent` (or the Smart Model Router).
pub fn run_agent_task(store: &Store, task_id: &str) -> Result<AgentTask> {
    let mut tasks = load_agent_tasks(store)?;
    let idx = tasks
        .iter()
        .position(|t| t.id == task_id)
        .ok_or_else(|| SpecBoxError::NotFound(format!("agent task '{task_id}'")))?;

    tasks[idx].status = TaskStatus::Running;
    tasks[idx].attempts = tasks[idx].attempts.saturating_add(1);
    let prompt = tasks[idx].prompt.clone();
    let agent_id = tasks[idx].agent_id.clone();
    save_all_tasks(store, &tasks)?;

    let res = if let Some(aid) = agent_id {
        let agents = load_managed_agents(store)?;
        if let Some(agent) = agents.into_iter().find(|a| a.id == aid) {
            let mut scope_note = String::new();
            if !agent.allowed_mcps.is_empty() {
                scope_note.push_str(&format!(
                    "\n[Scope: Allowed MCPs only: {}]",
                    agent.allowed_mcps.join(", ")
                ));
            }
            if let Some(cap) = agent.max_budget_tokens {
                scope_note.push_str(&format!("\n[Budget: Target under ~{cap} tokens]"));
            }
            let full_prompt = format!(
                "[Role: {} — {}]\n{}{}\n\nTask:\n{}",
                agent.name, agent.role, agent.system_prompt, scope_note, prompt
            );
            run_agent_prompt(
                store,
                &AgentRunRequest {
                    provider: agent.provider,
                    model: agent.model,
                    endpoint: agent.endpoint,
                    api_key_secret: agent.api_key_secret,
                    prompt: full_prompt,
                    include_profile_context: true,
                    max_turns: agent.max_turns,
                },
            )?
        } else {
            run_routed_prompt(store, &prompt)?
        }
    } else {
        run_routed_prompt(store, &prompt)?
    };

    tasks[idx].status = if res.ok {
        TaskStatus::Completed
    } else {
        TaskStatus::Failed
    };
    tasks[idx].output = Some(res.response);
    tasks[idx].tool_calls_made = res.tool_calls_made;
    tasks[idx].duration_ms = res.duration_ms;
    tasks[idx].completed_at = Some(Utc::now().to_rfc3339());
    let updated = tasks[idx].clone();
    save_all_tasks(store, &tasks)?;
    Ok(updated)
}

/// Runs a multi-agent chain (`agent_ids` executed in order), piping each agent's output
/// into the next agent's prompt.
pub fn run_agent_pipeline(
    store: &Store,
    agent_ids: &[String],
    initial_prompt: &str,
) -> Result<Vec<AgentTask>> {
    clear_cancel_runs();
    let mut prev = initial_prompt.to_string();
    let mut completed = Vec::new();
    for (i, aid) in agent_ids.iter().enumerate() {
        if is_cancel_requested() {
            break;
        }
        let prompt = if i == 0 {
            prev.clone()
        } else {
            format!("Previous agent output:\n{prev}\n\nNow perform your role on this input.")
        };
        let created = create_agent_task(
            store,
            format!("Pipeline step {} ({aid})", i + 1),
            prompt,
            Some(aid.clone()),
        )?;
        let done = run_agent_task(store, &created.id)?;
        prev = done.output.clone().unwrap_or_default();
        let failed = done.status == TaskStatus::Failed;
        completed.push(done);
        if failed {
            break;
        }
    }
    Ok(completed)
}

/// Runs every currently `Queued` task whose dependencies are satisfied in FIFO order.
/// Stops cleanly if cancelled or when no remaining queued task is runnable.
pub fn run_all_queued_tasks(store: &Store) -> Result<Vec<AgentTask>> {
    clear_cancel_runs();
    let mut results = Vec::new();
    loop {
        if is_cancel_requested() {
            break;
        }
        let all = load_agent_tasks(store)?;
        let mut ready_ids: Vec<String> = all
            .iter()
            .filter(|t| t.status == TaskStatus::Queued && task_dependencies_ready(t, &all))
            .map(|t| t.id.clone())
            .collect();
        if ready_ids.is_empty() {
            break;
        }
        ready_ids.reverse();
        let next_id = ready_ids.remove(0);
        results.push(run_agent_task(store, &next_id)?);
    }
    Ok(results)
}

/// Removes all `Completed` tasks from `tasks.toml` and returns the count removed.
pub fn clear_completed_tasks(store: &Store) -> Result<usize> {
    let mut tasks = load_agent_tasks(store)?;
    let before = tasks.len();
    tasks.retain(|t| t.status != TaskStatus::Completed);
    let removed = before - tasks.len();
    if removed > 0 {
        save_all_tasks(store, &tasks)?;
    }
    Ok(removed)
}

/// Resets a task back to `Queued` so it can be re-executed.
pub fn requeue_task(store: &Store, task_id: &str) -> Result<AgentTask> {
    let mut tasks = load_agent_tasks(store)?;
    let idx = tasks
        .iter()
        .position(|t| t.id == task_id)
        .ok_or_else(|| SpecBoxError::NotFound(format!("agent task '{task_id}'")))?;
    tasks[idx].status = TaskStatus::Queued;
    tasks[idx].stop_reason = None;
    let updated = tasks[idx].clone();
    save_all_tasks(store, &tasks)?;
    Ok(updated)
}

/// Re-runs every currently `Failed` task in FIFO order.
pub fn retry_failed_tasks(store: &Store) -> Result<Vec<AgentTask>> {
    let mut failed_ids: Vec<String> = load_agent_tasks(store)?
        .into_iter()
        .filter(|t| t.status == TaskStatus::Failed)
        .map(|t| t.id)
        .collect();
    failed_ids.reverse();
    let mut results = Vec::new();
    for id in failed_ids {
        requeue_task(store, &id)?;
        results.push(run_agent_task(store, &id)?);
    }
    Ok(results)
}

/// Resets any tasks stuck in `Running` (e.g. after an unexpected shutdown) back to `Queued`.
pub fn reset_stuck_running_tasks(store: &Store) -> Result<usize> {
    let mut tasks = load_agent_tasks(store)?;
    let mut count = 0usize;
    for t in &mut tasks {
        if t.status == TaskStatus::Running {
            t.status = TaskStatus::Queued;
            t.stop_reason = Some("recovered".to_string());
            count += 1;
        }
    }
    if count > 0 {
        save_all_tasks(store, &tasks)?;
    }
    Ok(count)
}

/// Keeps only the newest `keep_latest` tasks in `tasks.toml`, returning how many were pruned.
pub fn prune_old_tasks(store: &Store, keep_latest: usize) -> Result<usize> {
    let mut tasks = load_agent_tasks(store)?;
    if tasks.len() <= keep_latest {
        return Ok(0);
    }
    let removed = tasks.len() - keep_latest;
    tasks.truncate(keep_latest);
    save_all_tasks(store, &tasks)?;
    Ok(removed)
}

/// Renders the task history as a concise Markdown report.
pub fn export_tasks_markdown(store: &Store) -> Result<String> {
    let tasks = load_agent_tasks(store)?;
    let mut md = String::from("# SpecBox Agentic Task Report\n\n");
    if tasks.is_empty() {
        md.push_str("_No tasks recorded._\n");
        return Ok(md);
    }
    for t in tasks {
        let agent = t.agent_id.as_deref().unwrap_or("router");
        let reason = t.stop_reason.as_deref().unwrap_or("-");
        md.push_str(&format!(
            "## {} ({:?})\n- **ID:** `{}`\n- **Agent:** `{}`\n- **Duration:** {}ms · **Attempts:** {} · **Stop Reason:** `{}`\n\n",
            t.title, t.status, t.id, agent, t.duration_ms, t.attempts, reason
        ));
        if let Some(out) = t.output.as_deref() {
            md.push_str(&format!("```\n{}\n```\n\n", out.trim()));
        }
    }
    Ok(md)
}

/// Iteratively runs an agent on `goal`, feeding each output back as context for the next step,
/// until `stop_phrase` appears (case-insensitive), output stagnates, or `max_iterations` is reached.
pub fn run_continuous_goal_loop(
    store: &Store,
    agent_id: Option<String>,
    goal: &str,
    max_iterations: usize,
    stop_phrase: &str,
) -> Result<Vec<AgentTask>> {
    let iters = max_iterations.clamp(1, 20);
    let stop = if stop_phrase.trim().is_empty() {
        "DONE"
    } else {
        stop_phrase.trim()
    };
    let stop_lower = stop.to_ascii_lowercase();
    clear_cancel_runs();
    let mut prev_output = String::new();
    let mut prev_trimmed = String::new();
    let mut history = Vec::new();

    for i in 1..=iters {
        if is_cancel_requested() {
            break;
        }
        let prompt = if i == 1 {
            format!(
                "Goal:\n{goal}\n\nWork iteratively. When the goal is fully satisfied, include the exact word `{stop}` in your response."
            )
        } else {
            format!(
                "Goal:\n{goal}\n\nPrevious iteration ({}) output:\n{prev_output}\n\nReview and improve upon the previous iteration. Include `{stop}` when completely finished.",
                i - 1
            )
        };
        let created = create_agent_task(
            store,
            format!("Loop {i}/{iters}: {}", goal.chars().take(40).collect::<String>()),
            prompt,
            agent_id.clone(),
        )?;
        let mut done = run_agent_task(store, &created.id)?;
        let out_text = done.output.clone().unwrap_or_default();
        let trimmed = out_text.trim().to_string();
        let failed = done.status == TaskStatus::Failed;
        let matched_stop = out_text.to_ascii_lowercase().contains(&stop_lower);
        let stagnated = i > 1 && !trimmed.is_empty() && trimmed == prev_trimmed;

        let reason = if failed {
            Some("failed".to_string())
        } else if matched_stop {
            Some("stop_phrase".to_string())
        } else if stagnated {
            Some("stagnated".to_string())
        } else if i == iters {
            Some("max_iterations".to_string())
        } else {
            None
        };

        if reason.is_some() {
            done.stop_reason = reason.clone();
            let mut tasks = load_agent_tasks(store)?;
            if let Some(t) = tasks.iter_mut().find(|t| t.id == done.id) {
                t.stop_reason = reason;
                save_all_tasks(store, &tasks)?;
            }
        }

        prev_output = out_text;
        prev_trimmed = trimmed;
        history.push(done);
        if failed || matched_stop || stagnated {
            break;
        }
    }

    Ok(history)
}

/// Retries a task up to `max_attempts`, feeding the failure message into the next attempt.
pub fn run_task_with_retries(
    store: &Store,
    task_id: &str,
    max_attempts: usize,
) -> Result<AgentTask> {
    let attempts = max_attempts.clamp(1, 5);
    let mut last = run_agent_task(store, task_id)?;
    for attempt in 2..=attempts {
        if last.status == TaskStatus::Completed {
            break;
        }
        let err_hint = last.output.clone().unwrap_or_default();
        let mut tasks = load_agent_tasks(store)?;
        if let Some(t) = tasks.iter_mut().find(|t| t.id == task_id) {
            t.prompt = format!(
                "{}\n\n[Retry {attempt}/{attempts} — previous error]\n{}",
                t.prompt,
                err_hint.chars().take(400).collect::<String>()
            );
            t.status = TaskStatus::Queued;
            save_all_tasks(store, &tasks)?;
        }
        last = run_agent_task(store, task_id)?;
    }
    Ok(last)
}
