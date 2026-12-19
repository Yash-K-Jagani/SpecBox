use serde::Serialize;
use std::collections::BTreeMap;

use crate::error::Result;
use crate::guardrails::load_audit_log;
use crate::store::Store;

#[derive(Debug, Clone, Serialize)]
pub struct McpTelemetryStat {
    pub mcp: String,
    pub calls: usize,
    pub ok_count: usize,
    pub error_count: usize,
    pub denied_count: usize,
    pub avg_latency_ms: u64,
    pub p95_latency_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TelemetrySummary {
    pub total_calls: usize,
    pub ok_count: usize,
    pub error_count: usize,
    pub denied_count: usize,
    pub avg_latency_ms: u64,
    pub p95_latency_ms: u64,
    pub by_mcp: Vec<McpTelemetryStat>,
}

fn percentile_95(sorted: &[u64]) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((sorted.len() as f64) * 0.95).ceil() as usize;
    sorted[idx.saturating_sub(1).min(sorted.len() - 1)]
}

/// Aggregates `audit.jsonl` into per-MCP reliability and p50/p95 latency telemetry.
pub fn compute_telemetry(store: &Store) -> Result<TelemetrySummary> {
    let entries = load_audit_log(store, 0)?;
    let mut total_calls = 0usize;
    let mut ok_count = 0usize;
    let mut error_count = 0usize;
    let mut denied_count = 0usize;
    let mut all_latencies = Vec::new();
    let mut grouped: BTreeMap<String, (usize, usize, usize, usize, Vec<u64>)> = BTreeMap::new();

    for e in entries {
        total_calls += 1;
        all_latencies.push(e.duration_ms);
        let g = grouped.entry(e.mcp).or_insert((0, 0, 0, 0, Vec::new()));
        g.0 += 1;
        g.4.push(e.duration_ms);
        if e.status == "ok" {
            ok_count += 1;
            g.1 += 1;
        } else if e.status == "denied" {
            denied_count += 1;
            g.3 += 1;
        } else {
            error_count += 1;
            g.2 += 1;
        }
    }

    all_latencies.sort_unstable();
    let avg_latency_ms = if all_latencies.is_empty() {
        0
    } else {
        all_latencies.iter().sum::<u64>() / all_latencies.len() as u64
    };
    let p95_latency_ms = percentile_95(&all_latencies);

    let mut by_mcp = Vec::new();
    for (mcp, (calls, ok, err, denied, mut lats)) in grouped {
        lats.sort_unstable();
        let avg = if lats.is_empty() {
            0
        } else {
            lats.iter().sum::<u64>() / lats.len() as u64
        };
        let p95 = percentile_95(&lats);
        by_mcp.push(McpTelemetryStat {
            mcp,
            calls,
            ok_count: ok,
            error_count: err,
            denied_count: denied,
            avg_latency_ms: avg,
            p95_latency_ms: p95,
        });
    }
    by_mcp.sort_by(|a, b| b.calls.cmp(&a.calls));

    Ok(TelemetrySummary {
        total_calls,
        ok_count,
        error_count,
        denied_count,
        avg_latency_ms,
        p95_latency_ms,
        by_mcp,
    })
}
