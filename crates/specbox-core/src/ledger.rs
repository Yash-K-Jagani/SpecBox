use serde::Serialize;
use std::collections::BTreeMap;

use crate::error::Result;
use crate::guardrails::load_audit_log;
use crate::orchestrator::{load_agent_tasks, load_managed_agents};
use crate::store::Store;

#[derive(Debug, Clone, Serialize)]
pub struct LedgerRow {
    pub key: String,
    pub provider: String,
    pub model: String,
    pub tasks: usize,
    pub est_input_tokens: usize,
    pub est_output_tokens: usize,
    pub est_cost_usd: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LedgerSummary {
    pub total_tasks: usize,
    pub total_tool_calls: usize,
    pub total_input_tokens: usize,
    pub total_output_tokens: usize,
    pub total_est_cost_usd: f64,
    pub by_agent: Vec<LedgerRow>,
}

fn rate_per_1k(provider: &str, model: &str) -> (f64, f64) {
    let p = provider.to_ascii_lowercase();
    let m = model.to_ascii_lowercase();
    if p == "ollama" || p == "local" || p == "lmstudio" || p == "llamacpp" {
        return (0.0, 0.0);
    }
    if p == "gemini" {
        if m.contains("flash") {
            return (0.00015, 0.0006);
        }
        return (0.00125, 0.005);
    }
    if p == "anthropic" {
        if m.contains("haiku") {
            return (0.0008, 0.004);
        }
        if m.contains("opus") {
            return (0.015, 0.075);
        }
        return (0.003, 0.015);
    }
    if p == "openai" {
        if m.contains("mini") {
            return (0.00015, 0.0006);
        }
        return (0.0025, 0.01);
    }
    (0.001, 0.003)
}

/// Estimates cumulative token consumption and USD spend across recorded tasks and audit calls.
pub fn compute_cost_ledger(store: &Store) -> Result<LedgerSummary> {
    let tasks = load_agent_tasks(store)?;
    let agents = load_managed_agents(store)?;
    let agent_map: BTreeMap<String, (String, String)> = agents
        .into_iter()
        .map(|a| (a.id, (a.provider, a.model)))
        .collect();

    let mut rows: BTreeMap<String, LedgerRow> = BTreeMap::new();
    let mut total_input_tokens = 0usize;
    let mut total_output_tokens = 0usize;
    let mut total_est_cost_usd = 0.0f64;

    for t in &tasks {
        let key = t.agent_id.clone().unwrap_or_else(|| "router".to_string());
        let (provider, model) = agent_map
            .get(&key)
            .cloned()
            .unwrap_or_else(|| ("router".to_string(), "auto".to_string()));
        let in_tok = t.prompt.len().div_ceil(4);
        let out_tok = t.output.as_deref().map_or(0, |s| s.len().div_ceil(4));
        let (in_rate, out_rate) = rate_per_1k(&provider, &model);
        let cost = (in_tok as f64 / 1000.0) * in_rate + (out_tok as f64 / 1000.0) * out_rate;

        total_input_tokens += in_tok;
        total_output_tokens += out_tok;
        total_est_cost_usd += cost;

        let entry = rows.entry(key.clone()).or_insert_with(|| LedgerRow {
            key,
            provider,
            model,
            tasks: 0,
            est_input_tokens: 0,
            est_output_tokens: 0,
            est_cost_usd: 0.0,
        });
        entry.tasks += 1;
        entry.est_input_tokens += in_tok;
        entry.est_output_tokens += out_tok;
        entry.est_cost_usd += cost;
    }

    let mut by_agent: Vec<LedgerRow> = rows.into_values().collect();
    by_agent.sort_by_key(|r| std::cmp::Reverse(r.est_input_tokens + r.est_output_tokens));

    let total_tool_calls = load_audit_log(store, 10_000).map_or(0, |v| v.len());

    Ok(LedgerSummary {
        total_tasks: tasks.len(),
        total_tool_calls,
        total_input_tokens,
        total_output_tokens,
        total_est_cost_usd,
        by_agent,
    })
}
