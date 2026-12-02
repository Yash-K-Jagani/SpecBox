use std::collections::BTreeMap;
use std::fs;
use tempfile::TempDir;

use specbox_core::{
    import_from_targets, sync_all, McpServer, MemoryScope, Profile, Store, TargetId,
};

#[test]
fn test_init_and_sync_all_targets_preserves_manual_entries() {
    let tmp = TempDir::new().unwrap();
    let home = tmp.path().join("home");
    let store_root = home.join(".specbox");

    // Pre-populate a manual MCP in Cursor and manual markdown in Claude Code
    let cursor_dir = home.join(".cursor");
    fs::create_dir_all(&cursor_dir).unwrap();
    fs::write(
        cursor_dir.join("mcp.json"),
        r#"{
  "mcpServers": {
    "manual-server": {
      "command": "node",
      "args": ["manual.js"]
    }
  }
}"#,
    )
    .unwrap();

    let claude_dir = home.join(".claude");
    fs::create_dir_all(&claude_dir).unwrap();
    fs::write(
        claude_dir.join("CLAUDE.md"),
        "# My Personal Notes\n\nKeep this intact.\n",
    )
    .unwrap();

    // Initialize SpecBox
    let store = Store::init(store_root).unwrap();

    // Add an MCP, a skill, a rule, and a memory entry
    store
        .upsert_mcp(
            "github",
            McpServer {
                enabled: true,
                description: Some("GitHub MCP".into()),
                command: Some("npx".into()),
                args: vec!["-y".into(), "@modelcontextprotocol/server-github".into()],
                env: BTreeMap::from([("GITHUB_TOKEN".into(), "${GITHUB_TOKEN}".into())]),
                url: None,
                headers: BTreeMap::new(),
                targets: None,
            },
        )
        .unwrap();

    store
        .create_skill_template("rust-review", Some("Review Rust code"))
        .unwrap();
    store
        .upsert_rule("concise", "Be concise and cite file paths.")
        .unwrap();
    store
        .add_memory(
            "Preferred Language".into(),
            "User prefers Rust for systems tooling.".into(),
            MemoryScope::Global,
            None,
            vec!["prefs".into()],
        )
        .unwrap();

    // Sync to all targets
    let report = sync_all(&store, &home, None, false, None).unwrap();
    assert_eq!(report.targets.len(), TargetId::all().len());

    // Verify Cursor kept manual-server and added github
    let cursor_json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(cursor_dir.join("mcp.json")).unwrap()).unwrap();
    assert!(cursor_json["mcpServers"]["manual-server"].is_object());
    assert_eq!(cursor_json["mcpServers"]["github"]["command"], "npx");

    // Verify OpenCode format
    let opencode_json: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(home.join(".config/opencode/opencode.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(opencode_json["mcp"]["github"]["type"], "local");
    assert_eq!(opencode_json["mcp"]["github"]["command"][0], "npx");

    // Verify Codex TOML format
    let codex_toml: toml::Value =
        toml::from_str(&fs::read_to_string(home.join(".codex/config.toml")).unwrap()).unwrap();
    assert_eq!(codex_toml["mcp_servers"]["github"]["command"].as_str(), Some("npx"));

    // Verify Claude Code CLAUDE.md kept personal notes AND added SpecBox block
    let claude_md = fs::read_to_string(claude_dir.join("CLAUDE.md")).unwrap();
    assert!(claude_md.contains("# My Personal Notes"));
    assert!(claude_md.contains("<!-- specbox:start -->"));
    assert!(claude_md.contains("Be concise and cite file paths."));
    assert!(claude_md.contains("User prefers Rust for systems tooling."));

    // Disable github MCP and re-sync: github should be removed, manual-server kept
    store.set_mcp_enabled("github", false).unwrap();
    sync_all(&store, &home, None, false, None).unwrap();
    let cursor_json_after: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(cursor_dir.join("mcp.json")).unwrap()).unwrap();
    assert!(cursor_json_after["mcpServers"]["manual-server"].is_object());
    assert!(cursor_json_after["mcpServers"]["github"].is_null());
}

#[test]
fn test_import_from_targets() {
    let tmp = TempDir::new().unwrap();
    let home = tmp.path().join("home");
    let store = Store::init(home.join(".specbox")).unwrap();

    // Seed Antigravity MCP config & skill
    let agy_dir = home.join(".gemini/antigravity");
    fs::create_dir_all(agy_dir.join("skills/my-skill")).unwrap();
    fs::write(
        agy_dir.join("skills/my-skill/SKILL.md"),
        "---\ndescription: Test skill\n---\nBody\n",
    )
    .unwrap();
    fs::write(
        agy_dir.join("mcp_config.json"),
        r#"{ "mcpServers": { "fs": { "command": "mcp-fs", "args": [] } } }"#,
    )
    .unwrap();

    let report = import_from_targets(&store, &home).unwrap();
    assert_eq!(report.imported_mcps, vec![("fs".to_string(), "antigravity".to_string())]);
    assert_eq!(
        report.imported_skills,
        vec![("my-skill".to_string(), "antigravity".to_string())]
    );
}

#[test]
fn test_profile_filtering_project_override_and_crud() {
    let tmp = TempDir::new().unwrap();
    let home = tmp.path().join("home");
    let project = tmp.path().join("my-repo");
    fs::create_dir_all(&project).unwrap();

    let store = Store::init(home.join(".specbox")).unwrap();

    store
        .upsert_mcp(
            "a",
            McpServer {
                enabled: true,
                description: None,
                command: Some("echo".into()),
                args: vec![],
                env: BTreeMap::new(),
                url: None,
                headers: BTreeMap::new(),
                targets: None,
            },
        )
        .unwrap();
    store
        .upsert_mcp(
            "b",
            McpServer {
                enabled: true,
                description: None,
                command: Some("echo".into()),
                args: vec![],
                env: BTreeMap::new(),
                url: None,
                headers: BTreeMap::new(),
                targets: None,
            },
        )
        .unwrap();

    store.create_skill_template("s1", None).unwrap();
    store.create_skill_template("s2", None).unwrap();
    store.upsert_rule("r1", "Rule 1").unwrap();
    store.upsert_rule("r2", "Rule 2").unwrap();

    // Disable & remove rule/skill
    store.set_rule_enabled("r2", false).unwrap();
    assert_eq!(store.list_rules().unwrap().iter().filter(|r| r.enabled).count(), 1);
    store.remove_rule("r2").unwrap();
    assert_eq!(store.list_rules().unwrap().len(), 1);
    store.remove_skill("s2").unwrap();
    assert_eq!(store.list_skills().unwrap().len(), 1);

    // Create a profile that only includes MCP "a"
    store
        .save_profile(&Profile {
            name: "work".into(),
            description: None,
            mcps: Some(vec!["a".into()]),
            skills: None,
            rules: None,
            memory_tags: None,
        })
        .unwrap();

    // Project .specbox.toml activates "work" and adds MCP "b" back for this repo
    fs::write(
        project.join(".specbox.toml"),
        "profile = \"work\"\nmcps = [\"b\"]\n",
    )
    .unwrap();

    let bundle = store.resolve_bundle(Some(&project)).unwrap();
    assert_eq!(bundle.profile_name, "work");
    assert!(bundle.mcps.contains_key("a"));
    assert!(bundle.mcps.contains_key("b"));
}
