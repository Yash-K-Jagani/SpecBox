use serde::Serialize;
use std::collections::BTreeMap;

use crate::error::Result;
use crate::evals::load_evals;
use crate::store::Store;
use crate::workflows::load_workflows;

#[derive(Debug, Clone, Serialize)]
pub struct ResourceLink {
    pub kind: String,
    pub name: String,
    pub used_by: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResourceGraph {
    pub mcp_usage: BTreeMap<String, Vec<String>>,
    pub secret_usage: BTreeMap<String, Vec<String>>,
    pub skill_usage: BTreeMap<String, Vec<String>>,
    pub rule_usage: BTreeMap<String, Vec<String>>,
}

/// Builds a reverse-dependency graph showing which Profiles, Workflows, Evals, and MCPs
/// reference each MCP, Secret, Skill, and Rule.
pub fn build_resource_graph(store: &Store) -> Result<ResourceGraph> {
    let mcps = store.load_mcps()?.servers;
    let profiles = store.list_profiles()?;
    let skills = store.list_skills()?;
    let rules = store.list_rules()?;
    let workflows = load_workflows(store).unwrap_or_default();
    let evals = load_evals(store).unwrap_or_default();

    let mut mcp_usage: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut secret_usage: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut skill_usage: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut rule_usage: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for (name, srv) in &mcps {
        mcp_usage.entry(name.clone()).or_default();
        for v in srv.env.values().chain(srv.headers.values()) {
            if let Some(key) = v.strip_prefix("${secret:").and_then(|r| r.strip_suffix('}')) {
                secret_usage
                    .entry(key.to_string())
                    .or_default()
                    .push(format!("mcp:{name}"));
            }
        }
    }

    for p in &profiles {
        if let Some(list) = &p.mcps {
            for m in list {
                mcp_usage.entry(m.clone()).or_default().push(format!("profile:{}", p.name));
            }
        } else {
            for m in mcps.keys() {
                mcp_usage.entry(m.clone()).or_default().push(format!("profile:{}", p.name));
            }
        }
        if let Some(list) = &p.skills {
            for s in list {
                skill_usage.entry(s.clone()).or_default().push(format!("profile:{}", p.name));
            }
        } else {
            for s in &skills {
                skill_usage.entry(s.name.clone()).or_default().push(format!("profile:{}", p.name));
            }
        }
        if let Some(list) = &p.rules {
            for r in list {
                rule_usage.entry(r.clone()).or_default().push(format!("profile:{}", p.name));
            }
        } else {
            for r in &rules {
                rule_usage.entry(r.name.clone()).or_default().push(format!("profile:{}", p.name));
            }
        }
    }

    for wf in &workflows {
        for step in &wf.steps {
            let entry = mcp_usage.entry(step.mcp.clone()).or_default();
            let tag = format!("workflow:{}", wf.id);
            if !entry.contains(&tag) {
                entry.push(tag);
            }
        }
    }

    for ev in &evals {
        let entry = mcp_usage.entry(ev.mcp.clone()).or_default();
        let tag = format!("eval:{}", ev.name);
        if !entry.contains(&tag) {
            entry.push(tag);
        }
    }

    Ok(ResourceGraph {
        mcp_usage,
        secret_usage,
        skill_usage,
        rule_usage,
    })
}
