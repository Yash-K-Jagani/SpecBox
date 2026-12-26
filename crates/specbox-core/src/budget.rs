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
    chars.div_ceil(4)
}

/// Zero-allocation estimate of serialized JSON byte length.
fn json_encoded_len(v: &serde_json::Value) -> usize {
    match v {
        serde_json::Value::Null => 4,
        serde_json::Value::Bool(true) => 4,
        serde_json::Value::Bool(false) => 5,
        serde_json::Value::Number(n) => n.to_string().len(),
        serde_json::Value::String(s) => s.len() + 2,
        serde_json::Value::Array(arr) => {
            if arr.is_empty() {
                2
            } else {
                2 + arr.len() - 1 + arr.iter().map(json_encoded_len).sum::<usize>()
            }
        }
        serde_json::Value::Object(map) => {
            if map.is_empty() {
                2
            } else {
                2 + map.len() - 1
                    + map
                        .iter()
                        .map(|(k, val)| k.len() + 3 + json_encoded_len(val))
                        .sum::<usize>()
            }
        }
    }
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

    let mut key_buf = String::with_capacity(64);
    for mcp_name in bundle.mcps.keys() {
        if let Some(probe) = cache.get(mcp_name) {
            let mut chars = 0usize;
            let mut active_count = 0usize;
            for t in &probe.tools {
                key_buf.clear();
                key_buf.push_str(mcp_name);
                key_buf.push(':');
                key_buf.push_str(&t.name);
                if cfg.disabled_tools.contains(&key_buf) {
                    continue;
                }
                active_count += 1;
                chars += t.name.len() + t.description.as_deref().map_or(0, str::len);
                if let Some(schema) = &t.input_schema {
                    chars += json_encoded_len(schema);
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
        let skill_md = skill.path.join("SKILL.md");
        let chars = std::fs::metadata(&skill_md)
            .map(|m| m.len() as usize)
            .unwrap_or_else(|_| {
                store
                    .read_skill_content(&skill.name)
                    .map(|s| s.len())
                    .unwrap_or(0)
            });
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

    items.sort_by_key(|a| std::cmp::Reverse(a.tokens));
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

#[derive(Debug, Clone, Serialize)]
pub struct ProfileComparison {
    pub profile_a: String,
    pub profile_b: String,
    pub tokens_a: usize,
    pub tokens_b: usize,
    pub token_delta: isize,
    pub mcps_only_in_a: Vec<String>,
    pub mcps_only_in_b: Vec<String>,
    pub skills_only_in_a: Vec<String>,
    pub skills_only_in_b: Vec<String>,
    pub rules_only_in_a: Vec<String>,
    pub rules_only_in_b: Vec<String>,
}

/// Compares two SpecBox profiles side-by-side without mutating active config.
pub fn compare_profiles(
    store: &Store,
    profile_a: &str,
    profile_b: &str,
) -> Result<ProfileComparison> {
    let mut cfg = store.load_config()?;
    let orig = cfg.active_profile.clone();

    cfg.active_profile = profile_a.to_string();
    store.save_config(&cfg)?;
    let bundle_a = store.resolve_bundle(None)?;
    let budget_a = analyze_context_budget(store, None)?;

    cfg.active_profile = profile_b.to_string();
    store.save_config(&cfg)?;
    let bundle_b = store.resolve_bundle(None)?;
    let budget_b = analyze_context_budget(store, None)?;

    cfg.active_profile = orig;
    store.save_config(&cfg)?;

    let mcps_a: Vec<String> = bundle_a.mcps.keys().cloned().collect();
    let mcps_b: Vec<String> = bundle_b.mcps.keys().cloned().collect();
    let skills_a: Vec<String> = bundle_a.skills.iter().map(|s| s.name.clone()).collect();
    let skills_b: Vec<String> = bundle_b.skills.iter().map(|s| s.name.clone()).collect();
    let rules_a: Vec<String> = bundle_a.rules.iter().map(|r| r.name.clone()).collect();
    let rules_b: Vec<String> = bundle_b.rules.iter().map(|r| r.name.clone()).collect();

    Ok(ProfileComparison {
        profile_a: profile_a.to_string(),
        profile_b: profile_b.to_string(),
        tokens_a: budget_a.total_tokens,
        tokens_b: budget_b.total_tokens,
        token_delta: budget_b.total_tokens as isize - budget_a.total_tokens as isize,
        mcps_only_in_a: mcps_a.iter().filter(|x| !mcps_b.contains(x)).cloned().collect(),
        mcps_only_in_b: mcps_b.iter().filter(|x| !mcps_a.contains(x)).cloned().collect(),
        skills_only_in_a: skills_a.iter().filter(|x| !skills_b.contains(x)).cloned().collect(),
        skills_only_in_b: skills_b.iter().filter(|x| !skills_a.contains(x)).cloned().collect(),
        rules_only_in_a: rules_a.iter().filter(|x| !rules_b.contains(x)).cloned().collect(),
        rules_only_in_b: rules_b.iter().filter(|x| !rules_a.contains(x)).cloned().collect(),
    })
}
