use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::{Duration, Instant};
use tempfile::TempDir;

use specbox_core::{
    analyze_context_budget, append_audit_log, compute_telemetry, detect_environments,
    lint_rules_and_skills, make_audit_entry, preview_sync_diffs, sync_all, McpServer,
    MemoryScope, Store,
};

fn run_bench<F: FnMut()>(name: &str, iters: u32, mut f: F) {
    // Warmup
    for _ in 0..3 {
        f();
    }
    let mut min = Duration::MAX;
    let mut max = Duration::ZERO;
    let mut total = Duration::ZERO;

    for _ in 0..iters {
        let start = Instant::now();
        f();
        let elapsed = start.elapsed();
        total += elapsed;
        if elapsed < min {
            min = elapsed;
        }
        if elapsed > max {
            max = elapsed;
        }
    }

    let mean_us = total.as_secs_f64() * 1_000_000.0 / (iters as f64);
    let ops_sec = if mean_us > 0.0 { 1_000_000.0 / mean_us } else { 0.0 };
    println!(
        "{:<32} iters={:<4} mean={:>9.2} us  min={:>9.2} us  max={:>9.2} us  ({:>8.1} ops/s)",
        name,
        iters,
        mean_us,
        min.as_secs_f64() * 1_000_000.0,
        max.as_secs_f64() * 1_000_000.0,
        ops_sec
    );
}

fn main() {
    let tmp = TempDir::new().unwrap();
    let home = tmp.path().join("home");
    let store = Store::init(home.join(".specbox")).unwrap();

    for i in 0..10 {
        store
            .upsert_mcp(
                &format!("mcp-{i}"),
                McpServer {
                    enabled: true,
                    description: Some(format!("Server {i}")),
                    command: Some("npx".into()),
                    args: vec!["-y".into(), format!("@org/mcp-{i}")],
                    env: BTreeMap::from([("TOKEN".into(), format!("val-{i}"))]),
                    url: None,
                    headers: BTreeMap::new(),
                    targets: None,
                },
            )
            .unwrap();
    }
    for i in 0..5 {
        store
            .create_skill_template(&format!("skill-{i}"), Some("Benchmark skill"))
            .unwrap();
        store
            .upsert_rule(&format!("rule-{i}"), "Keep code concise and well-tested.")
            .unwrap();
    }
    for i in 0..20 {
        store
            .add_memory(
                format!("Memory {i}"),
                format!("Persistent context item {i}"),
                MemoryScope::Global,
                None,
                vec!["bench".into()],
            )
            .unwrap();
    }

    for i in 0..200 {
        append_audit_log(
            &store,
            &make_audit_entry("proxy", &format!("mcp-{}", i % 10), "read", "ok", 10 + (i % 50) as u64, "ok"),
        )
        .unwrap();
    }

    println!("SpecBox v{} Core Benchmarks (Post-Optimization)", env!("CARGO_PKG_VERSION"));
    println!("{}", "-".repeat(96));

    run_bench("load_config (cached)", 500, || {
        black_box(store.load_config().unwrap());
    });

    run_bench("load_mcps (cached)", 500, || {
        black_box(store.load_mcps().unwrap());
    });

    run_bench("compute_telemetry (cached)", 500, || {
        black_box(compute_telemetry(&store).unwrap());
    });

    run_bench("analyze_context_budget", 100, || {
        black_box(analyze_context_budget(&store, None).unwrap());
    });

    run_bench("lint_rules_and_skills", 100, || {
        black_box(lint_rules_and_skills(&store).unwrap());
    });

    run_bench("resolve_bundle (10m/5s/5r/20mem)", 100, || {
        black_box(store.resolve_bundle(None).unwrap());
    });

    run_bench("preview_sync_diffs (10 targets)", 50, || {
        black_box(preview_sync_diffs(&store, &home, None).unwrap());
    });

    run_bench("sync_all_dry_run (10 targets)", 50, || {
        black_box(sync_all(&store, &home, None, true, None).unwrap());
    });

    run_bench("sync_all_write (10 targets)", 20, || {
        black_box(sync_all(&store, &home, None, false, None).unwrap());
    });

    run_bench("detect_environments (TTL cached)", 50, || {
        black_box(detect_environments());
    });
}
