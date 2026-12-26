use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

const TELEMETRY_TTL: Duration = Duration::from_millis(500);

use crate::error::Result;
use crate::guardrails::load_audit_log;
use crate::store::Store;

type TelemetryCacheMap = HashMap<PathBuf, (Instant, Option<SystemTime>, u64, TelemetrySummary)>;

fn telemetry_cache() -> &'static Mutex<TelemetryCacheMap> {
    static CACHE: OnceLock<Mutex<TelemetryCacheMap>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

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

/// Aggregates `audit.jsonl` into per-MCP reliability and p50/p95 latency telemetry (mtime-cached).
pub fn compute_telemetry(store: &Store) -> Result<TelemetrySummary> {
    let audit_path = store.root().join("audit.jsonl");
    if let Ok(guard) = telemetry_cache().lock() {
        if let Some((at, _, _, val)) = guard.get(&audit_path) {
            if at.elapsed() < TELEMETRY_TTL {
                return Ok(val.clone());
            }
        }
    }
    let (mtime, len) = match fs::metadata(&audit_path) {
        Ok(m) => (m.modified().ok(), m.len()),
        Err(_) => (None, 0),
    };
    if let Ok(mut guard) = telemetry_cache().lock() {
        if let Some((at, cm, cl, val)) = guard.get_mut(&audit_path) {
            if *cm == mtime && *cl == len {
                *at = Instant::now();
                return Ok(val.clone());
            }
        }
    }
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
    by_mcp.sort_by_key(|a| std::cmp::Reverse(a.calls));

    let summary = TelemetrySummary {
        total_calls,
        ok_count,
        error_count,
        denied_count,
        avg_latency_ms,
        p95_latency_ms,
        by_mcp,
    };
    if let Ok(mut guard) = telemetry_cache().lock() {
        guard.insert(audit_path, (Instant::now(), mtime, len, summary.clone()));
    }
    Ok(summary)
}
