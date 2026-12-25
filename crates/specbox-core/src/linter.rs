use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

use crate::error::Result;
use crate::store::Store;

#[derive(Debug, Clone, Serialize)]
pub struct LintIssue {
    pub severity: String,
    pub kind: String,
    pub name: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LintReport {
    pub issues: Vec<LintIssue>,
    pub original_tokens: usize,
    pub compacted_tokens: usize,
    pub tokens_saved: usize,
    pub compacted_rules_preview: String,
}

fn est_tokens(chars: usize) -> usize {
    chars.div_ceil(4)
}

/// Lints all enabled Rules and Skills for missing headers/frontmatter, duplicate lines,
/// and bloat, and produces a compacted preview showing token savings.
pub fn lint_rules_and_skills(store: &Store) -> Result<LintReport> {
    let mut issues = Vec::new();
    let mut seen_lines: BTreeMap<String, String> = BTreeMap::new();
    let mut compact_parts = Vec::new();
    let mut orig_chars = 0usize;

    for rule in store.list_rules()? {
        if !rule.enabled {
            continue;
        }
        orig_chars += rule.content.len();
        let tokens = est_tokens(rule.content.len());
        if tokens > 1500 {
            issues.push(LintIssue {
                severity: "warn".to_string(),
                kind: "rule".to_string(),
                name: rule.name.clone(),
                message: format!("Rule is ~{tokens} tokens; consider splitting or compacting."),
            });
        }
        if !rule.content.lines().any(|l| l.trim_start().starts_with('#')) {
            issues.push(LintIssue {
                severity: "info".to_string(),
                kind: "rule".to_string(),
                name: rule.name.clone(),
                message: "Rule has no Markdown heading (`# Title`).".to_string(),
            });
        }

        let mut deduped = BTreeSet::new();
        let mut rule_compact = Vec::new();
        for line in rule.content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let norm = trimmed.to_ascii_lowercase();
            if norm.len() > 18 {
                if let Some(prev_rule) = seen_lines.get(&norm) {
                    if prev_rule != &rule.name {
                        issues.push(LintIssue {
                            severity: "warn".to_string(),
                            kind: "rule".to_string(),
                            name: rule.name.clone(),
                            message: format!("Duplicate instruction also appears in rule '{prev_rule}': \"{trimmed}\""),
                        });
                    }
                } else {
                    seen_lines.insert(norm.clone(), rule.name.clone());
                }
            }
            if deduped.insert(norm) {
                rule_compact.push(trimmed.to_string());
            }
        }
        compact_parts.push(format!("## {}\n{}", rule.name, rule_compact.join("\n")));
    }

    for skill in store.list_skills()? {
        if !skill.enabled {
            continue;
        }
        if let Ok(content) = store.read_skill_content(&skill.name) {
            if !content.trim_start().starts_with("---") {
                issues.push(LintIssue {
                    severity: "warn".to_string(),
                    kind: "skill".to_string(),
                    name: skill.name.clone(),
                    message: "SKILL.md is missing YAML frontmatter (`---`).".to_string(),
                });
            }
            if content.trim().len() < 40 {
                issues.push(LintIssue {
                    severity: "info".to_string(),
                    kind: "skill".to_string(),
                    name: skill.name.clone(),
                    message: "Skill content is very short (<40 chars).".to_string(),
                });
            }
        }
    }

    let compacted_rules_preview = compact_parts.join("\n\n");
    let original_tokens = est_tokens(orig_chars);
    let compacted_tokens = est_tokens(compacted_rules_preview.len());
    let tokens_saved = original_tokens.saturating_sub(compacted_tokens);

    Ok(LintReport {
        issues,
        original_tokens,
        compacted_tokens,
        tokens_saved,
        compacted_rules_preview,
    })
}
