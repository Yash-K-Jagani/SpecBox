use serde::Serialize;
use std::path::Path;

use crate::error::Result;
use crate::probe::load_tools_cache;
use crate::store::Store;

#[derive(Debug, Clone, Serialize)]
pub struct BudgetItem {
    pub category: String,
    pub name: String,
    pub tokens: usize,
    pub chars: usize,
    pub note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContextBudgetReport {
    pub total_tokens: usize,
    pub mcp_tools_tokens: usize,
    pub skills_tokens: usize,
    pub rules_tokens: usize,
    pub memory_tokens: usize,
    pub items: Vec<BudgetItem>,
    pub recommendations: Vec<String>,
}

fn estimate_tokens(chars: usize) -> usize {
    (chars + 3) / 4
}

/// Estimates how many context-window tokens the active profile's MCP tool schemas,
/// skills, rules, and memories consume, and produces actionable trimming recommendations.
pub fn analyze_context_budget(
    store: &Store,
    project_dir: Option<&Path>,
) -> Result<ContextBudgetReport> {
    let cfg = store.load_config()?;
    let bundle = store.resolve_bundle(project_dir)?;
    let cache = load_tools_cache(store)?;

    let mut items = Vec::new();
    let mut mcp_tools_tokens = 0usize;
    let mut skills_tokens = 0usize;
    let mut rules_tokens = 0usize;
    let mut memory_tokens = 0usize;
    let mut recommendations = Vec::new();

    for mcp_name in bundle.mcps.keys() {
        if let Some(probe) = cache.get(mcp_name) {
            let mut chars = 0usize;
            let mut active_count = 0usize;
            for t in &probe.tools {
                let full = format!("{mcp_name}:{}", t.name);
                if cfg.disabled_tools.contains(&full) {
                    continue;
                }
                active_count += 1;
                chars += t.name.len() + t.description.as_deref().map_or(0, str::len);
                if let Some(schema) = &t.input_schema {
                    chars += serde_json::to_string(schema).map_or(0, |s| s.len());
                }
            }
            let tokens = estimate_tokens(chars);
            mcp_tools_tokens += tokens;
            if tokens > 2500 {
                recommendations.push(format!(
                    "MCP '{mcp_name}' uses ~{tokens} tokens ({active_count} tools). Disable unused tools in Agent Tools or use a scoped Profile."
                ));
            }
            items.push(BudgetItem {
                category: "mcp-tools".to_string(),
                name: mcp_name.clone(),
                tokens,
                chars,
                note: format!("{active_count} enabled tool(s)"),
            });
        }
    }

    for skill in &bundle.skills {
        let chars = store
            .read_skill_content(&skill.name)
            .map(|s| s.len())
            .unwrap_or(0);
        let tokens = estimate_tokens(chars);
        skills_tokens += tokens;
        items.push(BudgetItem {
            category: "skill".to_string(),
            name: skill.name.clone(),
            tokens,
            chars,
            note: skill.description.clone().unwrap_or_default(),
        });
    }

    for rule in &bundle.rules {
        let chars = rule.content.len();
        let tokens = estimate_tokens(chars);
        rules_tokens += tokens;
        items.push(BudgetItem {
            category: "rule".to_string(),
            name: rule.name.clone(),
            tokens,
            chars,
            note: format!("{} lines", rule.content.lines().count()),
        });
    }

    for mem in &bundle.memories {
        let chars = mem.title.len() + mem.content.len();
        let tokens = estimate_tokens(chars);
        memory_tokens += tokens;
        items.push(BudgetItem {
            category: "memory".to_string(),
            name: mem.title.clone(),
            tokens,
            chars,
            note: mem.tags.join(", "),
        });
    }

    items.sort_by(|a, b| b.tokens.cmp(&a.tokens));
    let total_tokens = mcp_tools_tokens + skills_tokens + rules_tokens + memory_tokens;

    if total_tokens > 12_000 {
        recommendations.push(format!(
            "Total active AI context overhead is ~{total_tokens} tokens. Consider splitting into task-specific Profiles (e.g. frontend, backend, review)."
        ));
    }
    if recommendations.is_empty() {
        recommendations.push("Context budget looks lean and well-balanced.".to_string());
    }

    Ok(ContextBudgetReport {
        total_tokens,
        mcp_tools_tokens,
        skills_tokens,
        rules_tokens,
        memory_tokens,
        items,
        recommendations,
    })
}
