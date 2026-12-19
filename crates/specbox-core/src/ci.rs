use serde::Serialize;
use serde_json::{json, Value};
use std::path::Path;

use crate::budget::analyze_context_budget;
use crate::error::Result;
use crate::evals::run_eval_suite;
use crate::security::security_audit;
use crate::store::Store;

#[derive(Debug, Clone, Serialize)]
pub struct CiCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CiGateReport {
    pub passed: bool,
    pub security_findings: usize,
    pub total_tokens: usize,
    pub evals_passed: usize,
    pub evals_total: usize,
    pub checks: Vec<CiCheck>,
    pub sarif: Value,
}

/// Runs SpecBox CI/CD checks (security audit, context-window token budget threshold,
/// optional MCP eval suite) and produces a SARIF v2.1.0 report for GitHub Actions.
pub fn run_ci_gate(
    store: &Store,
    project_dir: Option<&Path>,
    max_tokens: Option<usize>,
    strict_security: bool,
    with_evals: bool,
) -> Result<CiGateReport> {
    let mut checks = Vec::new();
    let findings = security_audit(store)?;
    let high_count = findings
        .iter()
        .filter(|f| f.severity.eq_ignore_ascii_case("high"))
        .count();
    let sec_ok = if strict_security {
        findings.is_empty()
    } else {
        high_count == 0
    };
    checks.push(CiCheck {
        name: "security_audit".to_string(),
        passed: sec_ok,
        detail: format!("{} finding(s) ({} high)", findings.len(), high_count),
    });

    let budget = analyze_context_budget(store, project_dir)?;
    let budget_ok = max_tokens.map_or(true, |limit| budget.total_tokens <= limit);
    checks.push(CiCheck {
        name: "context_budget".to_string(),
        passed: budget_ok,
        detail: match max_tokens {
            Some(limit) => format!("~{} / {} tokens", budget.total_tokens, limit),
            None => format!("~{} tokens", budget.total_tokens),
        },
    });

    let mut evals_passed = 0usize;
    let mut evals_total = 0usize;
    if with_evals {
        let eval_results = run_eval_suite(store)?;
        evals_total = eval_results.len();
        evals_passed = eval_results.iter().filter(|r| r.passed).count();
        let eval_ok = evals_passed == evals_total;
        checks.push(CiCheck {
            name: "eval_suite".to_string(),
            passed: eval_ok,
            detail: format!("{evals_passed}/{evals_total} passed"),
        });
    }

    let sarif_results: Vec<Value> = findings
        .iter()
        .map(|f| {
            json!({
                "ruleId": format!("specbox/{}", f.category.to_lowercase().replace(' ', "-")),
                "level": if f.severity.eq_ignore_ascii_case("high") { "error" } else { "warning" },
                "message": { "text": format!("[{}] {}: {}", f.target, f.message, f.remediation) },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": "mcps.toml" }
                    }
                }]
            })
        })
        .collect();

    let sarif = json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "SpecBox",
                    "version": "0.5.0"
                }
            },
            "results": sarif_results
        }]
    });

    let passed = checks.iter().all(|c| c.passed);

    Ok(CiGateReport {
        passed,
        security_findings: findings.len(),
        total_tokens: budget.total_tokens,
        evals_passed,
        evals_total,
        checks,
        sarif,
    })
}
