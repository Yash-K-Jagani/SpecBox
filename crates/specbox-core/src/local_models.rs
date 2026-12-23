use serde::Serialize;
use serde_json::Value;

use crate::error::{Result, SpecBoxError};

#[derive(Debug, Clone, Serialize)]
pub struct LocalBackendStatus {
    pub name: String,
    pub endpoint: String,
    pub running: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalModelInfo {
    pub backend: String,
    pub name: String,
    pub size: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalInferenceReport {
    pub backends: Vec<LocalBackendStatus>,
    pub models: Vec<LocalModelInfo>,
}

fn curl_get_json(url: &str) -> Option<Value> {
    let out = crate::process_util::hidden_command("curl")
        .args(["-fsSL", "--max-time", "2", url])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

/// Discovers local LLM inference backends (Ollama, LM Studio, llama.cpp) and installed models in parallel.
pub fn discover_local_models() -> LocalInferenceReport {
    let ((ollama_b, ollama_m), (lms_b, lms_m), (llama_b, llama_m)) = std::thread::scope(|s| {
        let h1 = s.spawn(|| {
            let mut models = Vec::new();
            let backend = if let Some(val) = curl_get_json("http://127.0.0.1:11434/api/tags") {
                if let Some(arr) = val.get("models").and_then(|v| v.as_array()) {
                    for m in arr {
                        if let Some(name) = m.get("name").and_then(|v| v.as_str()) {
                            let size_mb = m
                                .get("size")
                                .and_then(|v| v.as_u64())
                                .map(|b| format!("{:.1} GB", b as f64 / 1_073_741_824.0));
                            models.push(LocalModelInfo {
                                backend: "Ollama".to_string(),
                                name: name.to_string(),
                                size: size_mb,
                            });
                        }
                    }
                }
                LocalBackendStatus {
                    name: "Ollama".to_string(),
                    endpoint: "http://127.0.0.1:11434".to_string(),
                    running: true,
                    detail: "HTTP API online".to_string(),
                }
            } else if let Ok(out) = crate::process_util::hidden_command("ollama").arg("list").output() {
                let ok = out.status.success();
                if ok {
                    let text = String::from_utf8_lossy(&out.stdout);
                    for line in text.lines().skip(1) {
                        let cols: Vec<&str> = line.split_whitespace().collect();
                        if let Some(name) = cols.first() {
                            models.push(LocalModelInfo {
                                backend: "Ollama".to_string(),
                                name: (*name).to_string(),
                                size: cols.get(2).zip(cols.get(3)).map(|(a, b)| format!("{a} {b}")),
                            });
                        }
                    }
                }
                LocalBackendStatus {
                    name: "Ollama".to_string(),
                    endpoint: "http://127.0.0.1:11434".to_string(),
                    running: ok,
                    detail: if ok { "CLI available" } else { "Installed, daemon stopped" }.to_string(),
                }
            } else {
                LocalBackendStatus {
                    name: "Ollama".to_string(),
                    endpoint: "http://127.0.0.1:11434".to_string(),
                    running: false,
                    detail: "Not detected".to_string(),
                }
            };
            (backend, models)
        });

        let h2 = s.spawn(|| probe_openai_compat("LM Studio", "http://127.0.0.1:1234/v1", "OpenAI-compatible API online"));
        let h3 = s.spawn(|| probe_openai_compat("llama.cpp", "http://127.0.0.1:8080/v1", "Server online"));
        (h1.join().unwrap(), h2.join().unwrap(), h3.join().unwrap())
    });

    let backends = vec![ollama_b, lms_b, llama_b];
    let mut models = ollama_m;
    models.extend(lms_m);
    models.extend(llama_m);

    LocalInferenceReport { backends, models }
}

fn probe_openai_compat(name: &str, endpoint: &str, online_msg: &str) -> (LocalBackendStatus, Vec<LocalModelInfo>) {
    let mut models = Vec::new();
    let url = format!("{endpoint}/models");
    let backend = if let Some(val) = curl_get_json(&url) {
        if let Some(arr) = val.get("data").and_then(|v| v.as_array()) {
            for m in arr {
                if let Some(id) = m.get("id").and_then(|v| v.as_str()) {
                    models.push(LocalModelInfo {
                        backend: name.to_string(),
                        name: id.to_string(),
                        size: None,
                    });
                }
            }
        }
        LocalBackendStatus {
            name: name.to_string(),
            endpoint: endpoint.to_string(),
            running: true,
            detail: online_msg.to_string(),
        }
    } else {
        LocalBackendStatus {
            name: name.to_string(),
            endpoint: endpoint.to_string(),
            running: false,
            detail: "Offline".to_string(),
        }
    };
    (backend, models)
}

pub fn pull_ollama_model(model: &str) -> Result<String> {
    let out = crate::process_util::hidden_command("ollama")
        .args(["pull", model])
        .output()
        .map_err(|e| SpecBoxError::InvalidConfig(format!("ollama unavailable: {e}")))?;
    let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(if msg.is_empty() {
            format!("Pulled {model}")
        } else {
            msg
        })
    } else {
        Err(SpecBoxError::InvalidConfig(if err.is_empty() {
            format!("Failed to pull {model}")
        } else {
            err
        }))
    }
}
