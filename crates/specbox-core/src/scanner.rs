use serde::Serialize;
use std::fs;
use std::path::Path;

use crate::sdks::{detect_workspace_sdks, SdkEntry};

#[derive(Debug, Clone, Serialize)]
pub struct ProjectScanReport {
    pub project_dir: String,
    pub detected_stacks: Vec<String>,
    pub env_keys_found: Vec<String>,
    pub has_dockerfile: bool,
    pub has_git: bool,
    pub detected_sdks: Vec<SdkEntry>,
    pub recommended_mcps: Vec<String>,
    pub recommended_rules: Vec<String>,
    pub recommended_skills: Vec<String>,
}

/// Scans a project directory for languages, frameworks, Dockerfiles, and `.env*` keys,
/// returning tailored MCP, Rule, Skill, and SDK recommendations.
pub fn scan_project(project_dir: &Path) -> ProjectScanReport {
    let mut stacks = Vec::new();
    let mut rec_mcps = vec!["filesystem".to_string(), "context7".to_string()];
    let mut rec_rules = vec!["security-hardening".to_string(), "concise-diffs".to_string()];
    let mut rec_skills = vec!["code-review".to_string()];

    let has_git = project_dir.join(".git").exists();
    if has_git {
        stacks.push("Git".to_string());
        rec_mcps.push("git".to_string());
        rec_mcps.push("github".to_string());
    }

    let has_dockerfile = project_dir.join("Dockerfile").exists()
        || project_dir.join("docker-compose.yml").exists()
        || project_dir.join("compose.yaml").exists();
    if has_dockerfile {
        stacks.push("Docker".to_string());
        rec_mcps.push("docker".to_string());
    }

    if project_dir.join("Cargo.toml").exists() {
        stacks.push("Rust".to_string());
        rec_rules.push("rust-idiomatic".to_string());
        rec_skills.push("rust-crate-audit".to_string());
    }
    if project_dir.join("package.json").exists() {
        if project_dir.join("tsconfig.json").exists() {
            stacks.push("TypeScript".to_string());
            rec_rules.push("typescript-strict".to_string());
        } else {
            stacks.push("JavaScript".to_string());
        }
        rec_mcps.push("playwright".to_string());
        rec_skills.push("frontend-ui".to_string());
    }
    if project_dir.join("pyproject.toml").exists() || project_dir.join("requirements.txt").exists() {
        stacks.push("Python".to_string());
        rec_rules.push("python-typing".to_string());
        rec_skills.push("python-env".to_string());
    }
    if project_dir.join("go.mod").exists() {
        stacks.push("Go".to_string());
    }
    if project_dir.join("pom.xml").exists()
        || project_dir.join("build.gradle").exists()
        || project_dir.join("build.gradle.kts").exists()
    {
        stacks.push("Java / JVM".to_string());
    }

    let mut env_keys = Vec::new();
    for env_file in [".env.example", ".env.sample", ".env.template"] {
        if let Ok(raw) = fs::read_to_string(project_dir.join(env_file)) {
            for line in raw.lines() {
                let t = line.trim();
                if t.is_empty() || t.starts_with('#') {
                    continue;
                }
                if let Some((k, _)) = t.split_once('=') {
                    let key = k.trim().to_string();
                    if !key.is_empty() && !env_keys.contains(&key) {
                        env_keys.push(key);
                    }
                }
            }
        }
    }

    if env_keys.iter().any(|k| k.contains("DATABASE") || k.contains("POSTGRES")) {
        rec_mcps.push("postgres".to_string());
    }

    let detected_sdks = detect_workspace_sdks(project_dir);

    ProjectScanReport {
        project_dir: project_dir.display().to_string(),
        detected_stacks: stacks,
        env_keys_found: env_keys,
        has_dockerfile,
        has_git,
        detected_sdks,
        recommended_mcps: rec_mcps,
        recommended_rules: rec_rules,
        recommended_skills: rec_skills,
    }
}
