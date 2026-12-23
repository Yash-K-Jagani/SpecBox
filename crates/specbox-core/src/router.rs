use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::agent_runner::{run_agent_prompt, AgentRunRequest, AgentRunResult};
use crate::error::Result;
use crate::store::Store;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelEndpoint {
    pub provider: String,
    pub model: String,
    pub endpoint: Option<String>,
    pub api_key_secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelRouterConfig {
    #[serde(default)]
    pub chain: Vec<ModelEndpoint>,
}

fn router_path(store: &Store) -> PathBuf {
    store.root().join("router.toml")
}

pub fn load_model_router(store: &Store) -> Result<ModelRouterConfig> {
    let path = router_path(store);
    if !path.exists() {
        return Ok(ModelRouterConfig {
            chain: vec![
                ModelEndpoint {
                    provider: "ollama".into(),
                    model: "llama3.2".into(),
                    endpoint: None,
                    api_key_secret: None,
                },
                ModelEndpoint {
                    provider: "gemini".into(),
                    model: "gemini-2.5-flash".into(),
                    endpoint: None,
                    api_key_secret: Some("GEMINI_API_KEY".into()),
                },
            ],
        });
    }
    let raw = fs::read_to_string(path)?;
    Ok(toml::from_str(&raw)?)
}

pub fn save_model_router(store: &Store, cfg: &ModelRouterConfig) -> Result<()> {
    fs::write(router_path(store), toml::to_string_pretty(cfg)?)?;
    Ok(())
}

/// Executes a prompt across the configured fallback chain, returning the first successful result.
pub fn run_routed_prompt(store: &Store, prompt: &str) -> Result<AgentRunResult> {
    let cfg = load_model_router(store)?;
    let mut last_err = None;
    for ep in cfg.chain {
        let req = AgentRunRequest {
            provider: ep.provider,
            model: ep.model,
            endpoint: ep.endpoint,
            api_key_secret: ep.api_key_secret,
            prompt: prompt.to_string(),
            include_profile_context: true,
            max_turns: 4,
        };
        let res = run_agent_prompt(store, &req)?;
        if res.ok {
            return Ok(res);
        }
        last_err = Some(res);
    }
    Ok(last_err.unwrap_or(AgentRunResult {
        ok: false,
        provider: "router".into(),
        model: "none".into(),
        response: "No model endpoints configured in router.toml".into(),
        tool_calls_made: Vec::new(),
        duration_ms: 0,
    }))
}
