use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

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
    fs::write(
        agents_path(store),
        toml::to_string_pretty(&ManagedAgentStore { agents })?,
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
    fs::write(
        agents_path(store),
        toml::to_string_pretty(&ManagedAgentStore { agents })?,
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
    fs::write(
        tasks_path(store),
        toml::to_string_pretty(&AgentTaskStore {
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
    let mut tasks = load_agent_tasks(store)?;
    let task = AgentTask {
        id: format!("task-{}", Utc::now().timestamp_millis()),
        title,
        prompt,
        agent_id,
        status: TaskStatus::Queued,
        output: None,
        tool_calls_made: Vec::new(),
        duration_ms: 0,
        created_at: Utc::now().to_rfc3339(),
        completed_at: None,
    };
    tasks.insert(0, task.clone());
    save_all_tasks(store, &tasks)?;
    Ok(task)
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
    let prompt = tasks[idx].prompt.clone();
    let agent_id = tasks[idx].agent_id.clone();
    save_all_tasks(store, &tasks)?;

    let res = if let Some(aid) = agent_id {
        let agents = load_managed_agents(store)?;
        if let Some(agent) = agents.into_iter().find(|a| a.id == aid) {
            let full_prompt = format!(
                "[Role: {} — {}]\n{}\n\nTask:\n{}",
                agent.name, agent.role, agent.system_prompt, prompt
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
    let mut prev = initial_prompt.to_string();
    let mut completed = Vec::new();
    for (i, aid) in agent_ids.iter().enumerate() {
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
