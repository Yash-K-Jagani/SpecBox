mod server;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::Colorize;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use specbox_core::{
    analyze_context_budget, auto_switch_profile, backup_init, backup_pull, backup_push,
    build_full_context, call_mcp_tool, check_drift, compare_profiles, compute_telemetry,
    detect_environments, detect_workspace_sdks, discover_local_models, doctor, export_bundle,
    export_encrypted_vault, export_team_manifest, import_bundle, import_encrypted_vault,
    import_from_targets, import_team_manifest, install_skill_from_git, install_skill_from_npx,
    lint_rules_and_skills, list_secret_keys, list_snapshots, load_agent_tasks, load_audit_log,
    load_environments, load_managed_agents, load_sdks, probe_all_mcps, pull_ollama_model,
    remove_sandbox, remove_sdk, remove_secret, rollback_snapshot, run_agent_prompt,
    run_agent_task, run_all_queued_tasks, run_ci_gate, run_continuous_goal_loop, run_eval_suite,
    run_sandbox_action, run_workflow_by_id,
    scan_project, search_remote_registry, security_audit, serve_mcp_proxy, serve_mcp_stdio,
    set_secret, sync_all, upsert_sandbox, upsert_sdk, create_agent_task, AgentRunRequest, EnvKind,
    McpServer, MemoryScope, PortableBundle, Profile, SandboxEnv, SdkEntry, SdkLanguage, Store,
    TargetId,
};

#[derive(Parser)]
#[command(
    name = "specbox",
    version,
    about = "Unified manager for AI MCPs, skills, configs, and memory"
)]
struct Cli {
    /// Override the SpecBox root directory (defaults to ~/.specbox)
    #[arg(long, global = true)]
    root: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize the SpecBox store (~/.specbox)
    Init,
    /// Show active profile, targets, and counts
    Status,
    /// Scan installed AI clients and import existing MCPs and skills
    Import,
    /// Sync MCPs, skills, rules, and memory to enabled AI clients
    Sync {
        /// Preview changes without writing files
        #[arg(long)]
        dry_run: bool,
        /// Sync only specific targets (e.g. --target cursor --target opencode)
        #[arg(long = "target")]
        targets: Vec<TargetId>,
    },
    /// Verify target paths and MCP command availability
    Doctor,
    /// Manage MCP servers
    Mcp {
        #[command(subcommand)]
        action: McpCmd,
    },
    /// Manage AI skills
    Skill {
        #[command(subcommand)]
        action: SkillCmd,
    },
    /// Manage reusable rules / instructions
    Rule {
        #[command(subcommand)]
        action: RuleCmd,
    },
    /// Manage persistent AI memory
    Memory {
        #[command(subcommand)]
        action: MemoryCmd,
    },
    /// Manage configuration profiles
    Profile {
        #[command(subcommand)]
        action: ProfileCmd,
    },
    /// Manage enabled AI client targets
    Target {
        #[command(subcommand)]
        action: TargetCmd,
    },
    /// Manage secrets in the OS keyring (referenced via ${secret:KEY})
    Secret {
        #[command(subcommand)]
        action: SecretCmd,
    },
    /// Git-backed backup and sync for ~/.specbox
    Backup {
        #[command(subcommand)]
        action: BackupCmd,
    },
    /// Initialize a per-project .specbox.toml in the current directory
    ProjectInit {
        /// Optional profile name to bind to this project
        #[arg(long)]
        profile: Option<String>,
    },
    /// Launch the SpecBox desktop app
    Ui,
    /// List saved pre-sync snapshots
    Snapshots,
    /// Rollback target configs to a saved snapshot ID
    Rollback { id: String },
    /// Start local SpecBox web server and UI (http://127.0.0.1:4040)
    Serve {
        #[arg(long, default_value_t = 4040)]
        port: u16,
    },
    /// Watch ~/.specbox for changes and auto-sync to enabled agents
    Watch {
        #[arg(long, default_value_t = 2)]
        interval_secs: u64,
    },
    /// Manage sandboxes and development environments
    Env {
        #[command(subcommand)]
        action: EnvCmd,
    },
    /// Manage AI and development SDKs
    Sdk {
        #[command(subcommand)]
        action: SdkCmd,
    },
    /// Run SpecBox as a stdio MCP server so AI agents can introspect your stack
    McpServer,
    /// Register SpecBox's built-in MCP server into ~/.specbox/mcps.toml
    SelfRegister,
    /// Print full JSON context (MCPs, tools, agents, skills, rules, memory, sandboxes)
    Context,
    /// Run security audit for plaintext secrets and unsafe configurations
    Audit {
        /// Exit with code 1 if any high-severity finding is detected
        #[arg(long)]
        strict: bool,
    },
    /// Detect target config files modified externally since the last sync
    Drift,
    /// Export entire SpecBox setup to a portable JSON bundle (secrets masked)
    Export { file: PathBuf },
    /// Import a portable JSON bundle into ~/.specbox
    ImportBundle { file: PathBuf },
    /// Run SpecBox as a unified MCP gateway/proxy aggregating enabled MCPs with guardrails & audit logging
    Proxy {
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Execute a live MCP tool call (`tools/call`) with guardrails and audit logging
    Call {
        mcp: String,
        tool: String,
        #[arg(long, default_value = "{}")]
        args: String,
    },
    /// Analyze context-window token usage across MCP tools, skills, rules, and memory
    Budget {
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Show recent MCP tool-call audit log entries
    AuditLog {
        #[arg(long, default_value_t = 30)]
        limit: usize,
    },
    /// Run a live lifecycle action (`status`, `start`, `stop`, `exec`, `remove`) on a sandbox
    Sandbox {
        action: String,
        id: String,
        #[arg(long)]
        cmd: Option<String>,
    },
    /// Search live remote registries (`npm`, `crates`, `github`) for MCP servers
    Registry {
        query: String,
        #[arg(long, default_value = "npm")]
        kind: String,
    },
    /// Export or import a team `.specbox.toml` manifest in a project directory
    Team {
        /// `export` or `import`
        action: String,
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Run all saved MCP eval cases (`evals.toml`)
    Eval,
    /// Run a saved multi-step tool workflow by ID
    Workflow { id: String },
    /// Show latency and reliability telemetry aggregated from `audit.jsonl`
    Telemetry,
    /// Auto-switch active SpecBox profile based on the project's detected language
    AutoProfile {
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Discover local LLM backends (Ollama, LM Studio, llama.cpp) or pull an Ollama model
    Models {
        #[arg(long)]
        pull: Option<String>,
    },
    /// Run a live prompt against Ollama, OpenAI, Anthropic, or Gemini with SpecBox rules & MCP tools
    Ask {
        prompt: String,
        #[arg(long, default_value = "ollama")]
        provider: String,
        #[arg(long, default_value = "llama3.2")]
        model: String,
        #[arg(long)]
        secret: Option<String>,
    },
    /// Compare two SpecBox profiles side-by-side (tokens, MCPs, skills, rules)
    Compare { a: String, b: String },
    /// Run CI/CD gate (security audit, token budget, optional evals) with SARIF output
    Ci {
        #[arg(long)]
        max_tokens: Option<usize>,
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        evals: bool,
        #[arg(long)]
        sarif: bool,
    },
    /// Scan a project directory and recommend MCPs, Rules, Skills, and SDKs
    Scan {
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Lint all enabled Rules and Skills for duplicates, missing frontmatter, and token savings
    Lint,
    /// Export or import a passphrase-encrypted secrets vault (`.specbox.secrets.enc`)
    Vault {
        action: String,
        file: PathBuf,
        #[arg(long)]
        passphrase: String,
    },
    /// List managed autonomous agent personas (`architect`, `reviewer`, `debugger`, custom)
    TeamAgents,
    /// Create and run an autonomous task via a managed agent (or Smart Model Router)
    Task {
        title: String,
        #[arg(long)]
        prompt: String,
        #[arg(long)]
        agent: Option<String>,
    },
    /// List agentic task queue and execution results
    Tasks,
    /// Run all currently queued agentic tasks in FIFO order
    RunQueue,
    /// Run an iterative continuous goal loop until `stop` phrase or `max_iters`
    Loop {
        #[arg(long)]
        goal: String,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long, default_value_t = 3)]
        max_iters: usize,
        #[arg(long, default_value = "DONE")]
        stop: String,
    },
    /// Show cumulative estimated token usage and USD spend per agent/model
    Ledger,
    /// Pin SHA-256 integrity hashes for all installed skills (`skills_lock.toml`)
    SkillsPin,
    /// Verify installed skills against pinned SHA-256 hashes in `skills_lock.toml`
    SkillsVerify,
    /// Run headless SpecBox daemon (HTTP API + webhook triggers + background scheduler)
    Daemon {
        #[arg(long, default_value_t = 4545)]
        port: u16,
    },
}

#[derive(Subcommand)]
enum McpCmd {
    /// Add or update an MCP server
    Add {
        name: String,
        #[arg(long)]
        command: Option<String>,
        #[arg(long = "arg")]
        args: Vec<String>,
        #[arg(long = "env", value_parser = parse_key_val)]
        env: Vec<(String, String)>,
        #[arg(long)]
        url: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long = "target")]
        targets: Vec<TargetId>,
    },
    /// List configured MCP servers
    List,
    /// Enable an MCP server
    Enable { name: String },
    /// Disable an MCP server
    Disable { name: String },
    /// Remove an MCP server
    Remove { name: String },
    /// Probe MCP server(s) with a live JSON-RPC initialize or TCP check
    Check { name: Option<String> },
}

#[derive(Subcommand)]
enum SkillCmd {
    /// Add a skill from an existing directory or create a new template
    Add {
        name: String,
        #[arg(long)]
        from: Option<PathBuf>,
        #[arg(long)]
        description: Option<String>,
    },
    /// Install a skill from a Git repository URL
    Install {
        url: String,
        #[arg(long)]
        path: Option<String>,
        #[arg(long)]
        name: Option<String>,
    },
    /// Install a skill via npx (`npx -y skills add <pkg>` or npm package)
    InstallNpx {
        package: String,
        #[arg(long)]
        name: Option<String>,
    },
    /// List skills
    List,
    /// Enable a skill
    Enable { name: String },
    /// Disable a skill
    Disable { name: String },
    /// Remove a skill
    Remove { name: String },
}

#[derive(Subcommand)]
enum RuleCmd {
    /// Add or update a rule
    Add {
        name: String,
        #[arg(long)]
        content: Option<String>,
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// List rules
    List,
    /// Enable a rule
    Enable { name: String },
    /// Disable a rule
    Disable { name: String },
    /// Remove a rule
    Remove { name: String },
}

#[derive(Subcommand)]
enum MemoryCmd {
    /// Add a persistent memory entry
    Add {
        title: String,
        content: String,
        #[arg(long = "tag")]
        tags: Vec<String>,
        #[arg(long)]
        project: Option<String>,
    },
    /// List or search memory entries
    List {
        #[arg(long)]
        search: Option<String>,
    },
    /// Remove a memory entry by ID
    Remove { id: String },
}

#[derive(Subcommand)]
enum ProfileCmd {
    /// Create a new profile
    Create {
        name: String,
        #[arg(long)]
        description: Option<String>,
    },
    /// Configure which MCPs, skills, rules, or memory tags a profile includes
    Set {
        name: String,
        #[arg(long, value_delimiter = ',')]
        mcps: Option<Vec<String>>,
        #[arg(long, value_delimiter = ',')]
        skills: Option<Vec<String>>,
        #[arg(long, value_delimiter = ',')]
        rules: Option<Vec<String>>,
        #[arg(long, value_delimiter = ',')]
        memory_tags: Option<Vec<String>>,
        #[arg(long)]
        all_mcps: bool,
        #[arg(long)]
        all_skills: bool,
        #[arg(long)]
        all_rules: bool,
    },
    /// Switch the active profile
    Use { name: String },
    /// List available profiles
    List,
}

#[derive(Subcommand)]
enum TargetCmd {
    /// List supported targets and whether they are enabled
    List,
    /// Enable a target client
    Enable { target: TargetId },
    /// Disable a target client
    Disable { target: TargetId },
}

#[derive(Subcommand)]
enum SecretCmd {
    /// Store a secret in the OS keyring
    Set { key: String, value: String },
    /// List registered secret key names
    List,
    /// Remove a secret from the OS keyring
    Remove { key: String },
}

#[derive(Subcommand)]
enum BackupCmd {
    /// Initialize ~/.specbox as a Git repo with a remote URL
    Init { remote: String },
    /// Commit and push ~/.specbox to origin
    Push {
        #[arg(long, short)]
        message: Option<String>,
    },
    /// Pull latest changes from origin into ~/.specbox
    Pull,
}

#[derive(Subcommand)]
enum EnvCmd {
    /// List configured sandboxes
    List,
    /// Detect installed dev runtimes, Docker containers, and WSL distros
    Detect,
    /// Add or update a sandbox environment
    Add {
        id: String,
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "local")]
        kind: String,
        #[arg(long)]
        path: Option<String>,
        #[arg(long)]
        target: Option<String>,
        #[arg(long)]
        notes: Option<String>,
    },
    /// Remove a sandbox environment
    Remove { id: String },
}

#[derive(Subcommand)]
enum SdkCmd {
    /// List configured SDKs
    List,
    /// Detect AI/MCP SDKs in the current workspace
    Detect,
    /// Add or update an SDK
    Add {
        id: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        package: String,
        #[arg(long, default_value = "typescript")]
        lang: String,
        #[arg(long)]
        env_key: Option<String>,
    },
    /// Remove an SDK
    Remove { id: String },
}

fn parse_key_val(s: &str) -> std::result::Result<(String, String), String> {
    let (k, v) = s
        .split_once('=')
        .ok_or_else(|| format!("expected KEY=VALUE, got '{s}'"))?;
    Ok((k.to_string(), v.to_string()))
}

fn resolve_store(root: Option<PathBuf>, init: bool) -> Result<Store> {
    let root = match root {
        Some(r) => r,
        None => Store::default_root()?,
    };
    if init {
        Ok(Store::init(root)?)
    } else {
        Ok(Store::open(root)?)
    }
}

fn home_dir() -> Result<PathBuf> {
    let base = Store::default_root()?;
    Ok(base
        .parent()
        .context("could not resolve home directory")?
        .to_path_buf())
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => {
            let store = resolve_store(cli.root, true)?;
            println!(
                "{} Initialized SpecBox at {}",
                "✓".green().bold(),
                store.root().display()
            );
        }
        Commands::Status => {
            let store = resolve_store(cli.root, false)?;
            let cfg = store.load_config()?;
            let cwd = std::env::current_dir().ok();
            let bundle = store.resolve_bundle(cwd.as_deref())?;
            let state = store.load_state()?;

            println!("{}", "SpecBox Status".bold());
            println!("  Store:          {}", store.root().display());
            println!("  Active Profile: {}", bundle.profile_name.cyan());
            println!(
                "  Targets:        {}",
                cfg.targets
                    .iter()
                    .map(|t| t.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            println!("  Active MCPs:    {}", bundle.mcps.len());
            println!("  Active Skills:  {}", bundle.skills.len());
            println!("  Active Rules:   {}", bundle.rules.len());
            println!("  Active Memory:  {}", bundle.memories.len());
            if let Some(last) = state.last_sync {
                println!("  Last Sync:      {}", last.to_rfc3339());
            }
        }
        Commands::Import => {
            let store = resolve_store(cli.root, false)?;
            let home = home_dir()?;
            let report = import_from_targets(&store, &home)?;
            println!("{}", "Import Complete".bold());
            for (name, target) in &report.imported_mcps {
                println!("  {} MCP '{}' from {}", "+".green(), name, target);
            }
            for (name, target) in &report.imported_skills {
                println!("  {} Skill '{}' from {}", "+".green(), name, target);
            }
            println!(
                "  Imported {} MCP(s), {} skill(s) ({} already present).",
                report.imported_mcps.len(),
                report.imported_skills.len(),
                report.skipped_existing
            );
        }
        Commands::Sync { dry_run, targets } => {
            let store = resolve_store(cli.root, false)?;
            let home = home_dir()?;
            let cwd = std::env::current_dir().ok();
            let filter = if targets.is_empty() {
                None
            } else {
                Some(targets.as_slice())
            };
            let report = sync_all(&store, &home, cwd.as_deref(), dry_run, filter)?;
            let prefix = if report.dry_run { "[dry-run] " } else { "" };
            println!(
                "{}Synced profile '{}':",
                prefix,
                report.profile_name.cyan()
            );
            for t in report.targets {
                let mcp_status = if t.mcp_changed { "updated" } else { "unchanged" };
                let instr_status = if t.instructions_changed {
                    "updated"
                } else {
                    "unchanged"
                };
                println!(
                    "  {} {:<15} mcps: {} ({}), skills: {} synced / {} removed, instructions: {}",
                    "•".cyan(),
                    t.target,
                    t.mcp_count,
                    mcp_status,
                    t.skills_synced,
                    t.skills_removed,
                    instr_status
                );
            }
        }
        Commands::Doctor => {
            let store = resolve_store(cli.root, false)?;
            let home = home_dir()?;
            let checks = doctor(&store, &home)?;
            for c in checks {
                let badge = if c.ok {
                    "✓".green().bold()
                } else {
                    "!".yellow().bold()
                };
                println!("  {} [{}] {}: {}", badge, c.category, c.name, c.detail);
            }
        }
        Commands::Mcp { action } => {
            let store = resolve_store(cli.root, false)?;
            match action {
                McpCmd::Add {
                    name,
                    command,
                    args,
                    env,
                    url,
                    description,
                    targets,
                } => {
                    let env_map: BTreeMap<String, String> = env.into_iter().collect();
                    let srv = McpServer {
                        enabled: true,
                        description,
                        command,
                        args,
                        env: env_map,
                        url,
                        headers: BTreeMap::new(),
                        targets: if targets.is_empty() {
                            None
                        } else {
                            Some(targets)
                        },
                    };
                    store.upsert_mcp(&name, srv)?;
                    println!("{} Saved MCP '{}'", "✓".green(), name);
                }
                McpCmd::List => {
                    let reg = store.load_mcps()?;
                    if reg.servers.is_empty() {
                        println!("No MCP servers configured.");
                    } else {
                        for (name, srv) in reg.servers {
                            let state = if srv.enabled {
                                "enabled".green()
                            } else {
                                "disabled".dimmed()
                            };
                            let endpoint = srv
                                .url
                                .as_deref()
                                .or(srv.command.as_deref())
                                .unwrap_or("-");
                            println!("  {:<20} [{}] {}", name.bold(), state, endpoint);
                        }
                    }
                }
                McpCmd::Enable { name } => {
                    store.set_mcp_enabled(&name, true)?;
                    println!("{} Enabled MCP '{}'", "✓".green(), name);
                }
                McpCmd::Disable { name } => {
                    store.set_mcp_enabled(&name, false)?;
                    println!("{} Disabled MCP '{}'", "✓".green(), name);
                }
                McpCmd::Remove { name } => {
                    store.remove_mcp(&name)?;
                    println!("{} Removed MCP '{}'", "✓".green(), name);
                }
                McpCmd::Check { name } => {
                    let reg = store.load_mcps()?;
                    let targets: Vec<_> = match name {
                        Some(n) => {
                            let srv = reg
                                .servers
                                .get(&n)
                                .with_context(|| format!("MCP '{n}' not found"))?;
                            vec![(n, srv.clone())]
                        }
                        None => reg.servers.into_iter().filter(|(_, s)| s.enabled).collect(),
                    };
                    if targets.is_empty() {
                        println!("No MCP servers to check.");
                    } else {
                        for res in probe_all_mcps(&targets) {
                            let badge = if res.ok {
                                "✓".green().bold()
                            } else {
                                "✗".red().bold()
                            };
                            println!("  {} {:<20} ({}ms) {}", badge, res.name, res.latency_ms, res.detail);
                        }
                    }
                }
            }
        }
        Commands::Skill { action } => {
            let store = resolve_store(cli.root, false)?;
            match action {
                SkillCmd::Add {
                    name,
                    from,
                    description,
                } => {
                    let path = if let Some(src) = from {
                        store.add_skill_from_dir(&name, &src)?
                    } else {
                        store.create_skill_template(&name, description.as_deref())?
                    };
                    println!("{} Added skill '{}' at {}", "✓".green(), name, path.display());
                }
                SkillCmd::Install { url, path, name } => {
                    let (skill_name, dest) =
                        install_skill_from_git(&store, &url, path.as_deref(), name.as_deref())?;
                    println!(
                        "{} Installed skill '{}' at {}",
                        "✓".green(),
                        skill_name,
                        dest.display()
                    );
                }
                SkillCmd::InstallNpx { package, name } => {
                    let (skill_name, dest) =
                        install_skill_from_npx(&store, &package, name.as_deref())?;
                    println!(
                        "{} Installed skill '{}' via npx at {}",
                        "✓".green(),
                        skill_name,
                        dest.display()
                    );
                }
                SkillCmd::List => {
                    let skills = store.list_skills()?;
                    if skills.is_empty() {
                        println!("No skills found.");
                    } else {
                        for s in skills {
                            let state = if s.enabled {
                                "enabled".green()
                            } else {
                                "disabled".dimmed()
                            };
                            let desc = s.description.as_deref().unwrap_or("");
                            println!("  {:<20} [{}] {}", s.name.bold(), state, desc);
                        }
                    }
                }
                SkillCmd::Enable { name } => {
                    store.set_skill_enabled(&name, true)?;
                    println!("{} Enabled skill '{}'", "✓".green(), name);
                }
                SkillCmd::Disable { name } => {
                    store.set_skill_enabled(&name, false)?;
                    println!("{} Disabled skill '{}'", "✓".green(), name);
                }
                SkillCmd::Remove { name } => {
                    store.remove_skill(&name)?;
                    println!("{} Removed skill '{}'", "✓".green(), name);
                }
            }
        }
        Commands::Rule { action } => {
            let store = resolve_store(cli.root, false)?;
            match action {
                RuleCmd::Add {
                    name,
                    content,
                    file,
                } => {
                    let body = match (content, file) {
                        (Some(c), _) => c,
                        (None, Some(f)) => fs::read_to_string(f)?,
                        (None, None) => {
                            anyhow::bail!("provide either --content or --file")
                        }
                    };
                    let path = store.upsert_rule(&name, &body)?;
                    println!("{} Saved rule '{}' at {}", "✓".green(), name, path.display());
                }
                RuleCmd::List => {
                    let rules = store.list_rules()?;
                    if rules.is_empty() {
                        println!("No rules configured.");
                    } else {
                        for r in rules {
                            let state = if r.enabled {
                                "enabled".green()
                            } else {
                                "disabled".dimmed()
                            };
                            println!("  {:<20} [{}]", r.name.bold(), state);
                        }
                    }
                }
                RuleCmd::Enable { name } => {
                    store.set_rule_enabled(&name, true)?;
                    println!("{} Enabled rule '{}'", "✓".green(), name);
                }
                RuleCmd::Disable { name } => {
                    store.set_rule_enabled(&name, false)?;
                    println!("{} Disabled rule '{}'", "✓".green(), name);
                }
                RuleCmd::Remove { name } => {
                    store.remove_rule(&name)?;
                    println!("{} Removed rule '{}'", "✓".green(), name);
                }
            }
        }
        Commands::Memory { action } => {
            let store = resolve_store(cli.root, false)?;
            match action {
                MemoryCmd::Add {
                    title,
                    content,
                    tags,
                    project,
                } => {
                    let scope = if project.is_some() {
                        MemoryScope::Project
                    } else {
                        MemoryScope::Global
                    };
                    let entry = store.add_memory(title, content, scope, project, tags)?;
                    println!("{} Added memory '{}' ({})", "✓".green(), entry.title, entry.id);
                }
                MemoryCmd::List { search } => {
                    let mems = store.load_memories()?;
                    let q = search.map(|s| s.to_ascii_lowercase());
                    let filtered: Vec<_> = mems
                        .entries
                        .into_iter()
                        .filter(|m| {
                            q.as_ref().is_none_or(|needle| {
                                m.title.to_ascii_lowercase().contains(needle)
                                    || m.content.to_ascii_lowercase().contains(needle)
                                    || m.tags.iter().any(|t| t.to_ascii_lowercase().contains(needle))
                            })
                        })
                        .collect();
                    if filtered.is_empty() {
                        println!("No memory entries found.");
                    } else {
                        for m in filtered {
                            let tags = if m.tags.is_empty() {
                                String::new()
                            } else {
                                format!(" [{}]", m.tags.join(", "))
                            };
                            println!("  {} {}{}: {}", m.id.cyan(), m.title.bold(), tags, m.content);
                        }
                    }
                }
                MemoryCmd::Remove { id } => {
                    store.remove_memory(&id)?;
                    println!("{} Removed memory '{}'", "✓".green(), id);
                }
            }
        }
        Commands::Profile { action } => {
            let store = resolve_store(cli.root, false)?;
            match action {
                ProfileCmd::Create { name, description } => {
                    store.save_profile(&Profile {
                        name: name.clone(),
                        description,
                        ..Default::default()
                    })?;
                    println!("{} Created profile '{}'", "✓".green(), name);
                }
                ProfileCmd::Set {
                    name,
                    mcps,
                    skills,
                    rules,
                    memory_tags,
                    all_mcps,
                    all_skills,
                    all_rules,
                } => {
                    let mut p = store.load_profile(&name)?;
                    if all_mcps {
                        p.mcps = None;
                    } else if let Some(m) = mcps {
                        p.mcps = Some(m);
                    }
                    if all_skills {
                        p.skills = None;
                    } else if let Some(s) = skills {
                        p.skills = Some(s);
                    }
                    if all_rules {
                        p.rules = None;
                    } else if let Some(r) = rules {
                        p.rules = Some(r);
                    }
                    if let Some(tags) = memory_tags {
                        p.memory_tags = Some(tags);
                    }
                    store.save_profile(&p)?;
                    println!("{} Updated profile '{}'", "✓".green(), name);
                }
                ProfileCmd::Use { name } => {
                    store.set_active_profile(&name)?;
                    println!("{} Active profile set to '{}'", "✓".green(), name);
                }
                ProfileCmd::List => {
                    let cfg = store.load_config()?;
                    for p in store.list_profiles()? {
                        let marker = if p.name == cfg.active_profile {
                            "*".green().bold()
                        } else {
                            " ".normal()
                        };
                        let desc = p.description.as_deref().unwrap_or("");
                        println!("  {} {:<15} {}", marker, p.name.bold(), desc);
                    }
                }
            }
        }
        Commands::Target { action } => {
            let store = resolve_store(cli.root, false)?;
            let mut cfg = store.load_config()?;
            match action {
                TargetCmd::List => {
                    for &t in TargetId::all() {
                        let enabled = cfg.targets.contains(&t);
                        let badge = if enabled {
                            "enabled".green()
                        } else {
                            "disabled".dimmed()
                        };
                        println!("  {:<16} [{}] {}", t.as_str().bold(), badge, t.display_name());
                    }
                }
                TargetCmd::Enable { target } => {
                    if !cfg.targets.contains(&target) {
                        cfg.targets.push(target);
                        store.save_config(&cfg)?;
                    }
                    println!("{} Enabled target '{}'", "✓".green(), target);
                }
                TargetCmd::Disable { target } => {
                    cfg.targets.retain(|t| *t != target);
                    store.save_config(&cfg)?;
                    println!("{} Disabled target '{}'", "✓".green(), target);
                }
            }
        }
        Commands::Secret { action } => {
            let store = resolve_store(cli.root, false)?;
            match action {
                SecretCmd::Set { key, value } => {
                    set_secret(&store, &key, &value)?;
                    println!(
                        "{} Stored secret '{}' in OS keyring (use ${{secret:{}}})",
                        "✓".green(),
                        key,
                        key
                    );
                }
                SecretCmd::List => {
                    let keys = list_secret_keys(&store)?;
                    if keys.is_empty() {
                        println!("No secrets registered.");
                    } else {
                        for k in keys {
                            println!("  • {}  (${{secret:{}}})", k.bold(), k);
                        }
                    }
                }
                SecretCmd::Remove { key } => {
                    remove_secret(&store, &key)?;
                    println!("{} Removed secret '{}'", "✓".green(), key);
                }
            }
        }
        Commands::Backup { action } => {
            let store = resolve_store(cli.root, false)?;
            match action {
                BackupCmd::Init { remote } => {
                    backup_init(&store, &remote)?;
                    println!("{} Initialized Git backup with remote '{}'", "✓".green(), remote);
                }
                BackupCmd::Push { message } => {
                    backup_push(&store, message.as_deref())?;
                    println!("{} Pushed backup to origin", "✓".green());
                }
                BackupCmd::Pull => {
                    backup_pull(&store)?;
                    println!("{} Pulled latest backup from origin", "✓".green());
                }
            }
        }
        Commands::ProjectInit { profile } => {
            let cwd = std::env::current_dir()?;
            let path = cwd.join(".specbox.toml");
            if path.exists() {
                anyhow::bail!("{} already exists", path.display());
            }
            let body = if let Some(p) = profile {
                format!("profile = \"{p}\"\nmcps = []\nskills = []\nrules = []\n")
            } else {
                "mcps = []\nskills = []\nrules = []\n".to_string()
            };
            fs::write(&path, body)?;
            println!("{} Created {}", "✓".green(), path.display());
        }
        Commands::Ui => {
            std::process::Command::new("specbox-app")
                .spawn()
                .context("failed to launch `specbox-app` (install with `cargo install --path crates/specbox-app`)")?;
            println!("{} Launched SpecBox desktop app", "✓".green());
        }
        Commands::Snapshots => {
            let store = resolve_store(cli.root, false)?;
            let snaps = list_snapshots(&store)?;
            if snaps.is_empty() {
                println!("No snapshots saved yet.");
            } else {
                for s in snaps {
                    println!(
                        "  {}  profile: {:<12} files: {}  ({})",
                        s.id.cyan(),
                        s.profile_name,
                        s.file_count,
                        s.created_at
                    );
                }
            }
        }
        Commands::Rollback { id } => {
            let store = resolve_store(cli.root, false)?;
            let count = rollback_snapshot(&store, &id)?;
            println!("{} Rolled back {} file(s) from snapshot '{}'", "✓".green(), count, id);
        }
        Commands::Serve { port } => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(server::run_server(cli.root, port))?;
        }
        Commands::Watch { interval_secs } => {
            let store = resolve_store(cli.root, false)?;
            let home = home_dir()?;
            let cwd = std::env::current_dir().ok();
            println!(
                "{} Watching {} every {}s (Ctrl+C to stop)...",
                "•".cyan(),
                store.root().display(),
                interval_secs
            );
            let mut last_sig = dir_signature(store.root());
            loop {
                std::thread::sleep(std::time::Duration::from_secs(interval_secs));
                let sig = dir_signature(store.root());
                if sig != last_sig {
                    last_sig = sig;
                    match sync_all(&store, &home, cwd.as_deref(), false, None) {
                        Ok(rep) => {
                            let changed = rep
                                .targets
                                .iter()
                                .filter(|t| t.mcp_changed || t.instructions_changed || t.skills_synced > 0)
                                .count();
                            println!(
                                "{} Auto-synced profile '{}' ({} target(s) checked)",
                                "✓".green(),
                                rep.profile_name,
                                changed
                            );
                        }
                        Err(e) => eprintln!("{} Auto-sync failed: {e}", "✗".red()),
                    }
                }
                if let Ok(ran) = specbox_core::run_due_schedules(&store, &home) {
                    for r in ran {
                        println!(
                            "{} Scheduled job '{}': {}",
                            if r.ok { "✓".green() } else { "✗".red() },
                            r.id,
                            r.detail
                        );
                    }
                }
            }
        }
        Commands::Env { action } => {
            let store = resolve_store(cli.root, false)?;
            match action {
                EnvCmd::List => {
                    let envs = load_environments(&store)?;
                    if envs.sandboxes.is_empty() {
                        println!("No sandboxes configured.");
                    } else {
                        for s in envs.sandboxes {
                            println!(
                                "  {} ({:?})  target: {}  path: {}",
                                s.name.bold(),
                                s.kind,
                                s.target.as_deref().unwrap_or("-"),
                                s.path.as_deref().unwrap_or("-")
                            );
                        }
                    }
                }
                EnvCmd::Detect => {
                    let rep = detect_environments();
                    println!("{}", "Runtimes".bold());
                    for r in rep.runtimes {
                        let badge = if r.available { "✓".green() } else { "·".dimmed() };
                        println!("  {} {:<10} {}", badge, r.name, r.version.as_deref().unwrap_or("not installed"));
                    }
                    println!("{}", "Discovered Sandboxes".bold());
                    for s in rep.discovered_sandboxes {
                        println!("  • {} ({:?}) {}", s.name.cyan(), s.kind, s.target.as_deref().unwrap_or(""));
                    }
                }
                EnvCmd::Add { id, name, kind, path, target, notes } => {
                    let k = match kind.to_ascii_lowercase().as_str() {
                        "docker" => EnvKind::Docker,
                        "wsl" => EnvKind::Wsl,
                        "worktree" => EnvKind::Worktree,
                        "devcontainer" => EnvKind::Devcontainer,
                        "custom" => EnvKind::Custom,
                        _ => EnvKind::Local,
                    };
                    upsert_sandbox(
                        &store,
                        SandboxEnv {
                            id: id.clone(),
                            name,
                            kind: k,
                            path,
                            target,
                            notes,
                            env: BTreeMap::new(),
                            enabled: true,
                        },
                    )?;
                    println!("{} Saved sandbox '{}'", "✓".green(), id);
                }
                EnvCmd::Remove { id } => {
                    remove_sandbox(&store, &id)?;
                    println!("{} Removed sandbox '{}'", "✓".green(), id);
                }
            }
        }
        Commands::Sdk { action } => {
            let store = resolve_store(cli.root, false)?;
            match action {
                SdkCmd::List => {
                    let data = load_sdks(&store)?;
                    if data.sdks.is_empty() {
                        println!("No SDKs configured.");
                    } else {
                        for s in data.sdks {
                            println!("  {} ({:?})  pkg: {}", s.name.bold(), s.language, s.package);
                        }
                    }
                }
                SdkCmd::Detect => {
                    let cwd = std::env::current_dir()?;
                    let found = detect_workspace_sdks(&cwd);
                    if found.is_empty() {
                        println!("No known AI/MCP SDKs detected in {}", cwd.display());
                    } else {
                        for s in found {
                            println!("  {} {} ({})", "+".green(), s.name, s.package);
                        }
                    }
                }
                SdkCmd::Add { id, name, package, lang, env_key } => {
                    let language = SdkLanguage::from_str_lossy(&lang);
                    upsert_sdk(
                        &store,
                        SdkEntry {
                            id: id.clone(),
                            name,
                            language,
                            package,
                            version: None,
                            docs_url: None,
                            env_key,
                            notes: None,
                            enabled: true,
                        },
                    )?;
                    println!("{} Saved SDK '{}'", "✓".green(), id);
                }
                SdkCmd::Remove { id } => {
                    remove_sdk(&store, &id)?;
                    println!("{} Removed SDK '{}'", "✓".green(), id);
                }
            }
        }
        Commands::McpServer => {
            let store = resolve_store(cli.root, false)?;
            let home = home_dir()?;
            serve_mcp_stdio(&store, &home)?;
        }
        Commands::SelfRegister => {
            let store = resolve_store(cli.root, false)?;
            store.upsert_mcp(
                "specbox",
                McpServer {
                    enabled: true,
                    description: Some("SpecBox introspection server for AI agents (tools, agents, skills, mcps, memory, sandboxes)".into()),
                    command: Some("specbox".into()),
                    args: vec!["mcp-server".into()],
                    env: BTreeMap::new(),
                    url: None,
                    headers: BTreeMap::new(),
                    targets: None,
                },
            )?;
            println!("{} Registered 'specbox' MCP server (`specbox mcp-server`). Run `specbox sync` to expose it to your agents.", "✓".green());
        }
        Commands::Context => {
            let store = resolve_store(cli.root, false)?;
            let home = home_dir()?;
            let cwd = std::env::current_dir().ok();
            let ctx = build_full_context(&store, &home, cwd.as_deref())?;
            println!("{}", serde_json::to_string_pretty(&ctx)?);
        }
        Commands::Audit { strict } => {
            let store = resolve_store(cli.root, false)?;
            let findings = security_audit(&store)?;
            let has_high = findings.iter().any(|f| f.severity == "high");
            if findings.is_empty() {
                println!("{} Security audit passed with 0 findings.", "✓".green().bold());
            } else {
                for f in &findings {
                    println!(
                        "  {} [{}] {}: {} -> {}",
                        "!".yellow().bold(),
                        f.severity,
                        f.target,
                        f.message,
                        f.remediation
                    );
                }
                if strict && has_high {
                    anyhow::bail!("strict security audit failed due to high-severity findings");
                }
            }
        }
        Commands::Drift => {
            let store = resolve_store(cli.root, false)?;
            let drifted = check_drift(&store)?;
            if drifted.is_empty() {
                println!("{} No external drift detected.", "✓".green().bold());
            } else {
                for d in drifted {
                    println!("  {} {} ({})", "!".yellow().bold(), d.path, d.status);
                }
            }
        }
        Commands::Export { file } => {
            let store = resolve_store(cli.root, false)?;
            let bundle = export_bundle(&store)?;
            fs::write(&file, serde_json::to_string_pretty(&bundle)?)?;
            println!("{} Exported SpecBox bundle to {}", "✓".green(), file.display());
        }
        Commands::ImportBundle { file } => {
            let store = resolve_store(cli.root, false)?;
            let raw = fs::read_to_string(&file)?;
            let bundle: PortableBundle = serde_json::from_str(&raw)?;
            let count = import_bundle(&store, bundle)?;
            println!("{} Imported {} item(s) from {}", "✓".green(), count, file.display());
        }
        Commands::Proxy { project } => {
            let store = resolve_store(cli.root, false)?;
            let home = home_dir()?;
            let proj = project.or_else(|| std::env::current_dir().ok());
            serve_mcp_proxy(&store, &home, proj.as_deref())?;
        }
        Commands::Call { mcp, tool, args } => {
            let store = resolve_store(cli.root, false)?;
            let parsed: serde_json::Value = serde_json::from_str(&args)?;
            let res = call_mcp_tool(&store, &mcp, &tool, parsed, "cli")?;
            println!(
                "{} {}:{} ({}ms, policy={})\n{}",
                if res.ok { "✓".green() } else { "✗".red() },
                res.mcp,
                res.tool,
                res.duration_ms,
                res.policy_status,
                res.raw_text
            );
        }
        Commands::Budget { project } => {
            let store = resolve_store(cli.root, false)?;
            let proj = project.or_else(|| std::env::current_dir().ok());
            let rep = analyze_context_budget(&store, proj.as_deref())?;
            println!(
                "Context Budget: ~{} tokens (MCP tools: {}, Skills: {}, Rules: {}, Memory: {})",
                rep.total_tokens,
                rep.mcp_tools_tokens,
                rep.skills_tokens,
                rep.rules_tokens,
                rep.memory_tokens
            );
            for item in rep.items.iter().take(12) {
                println!("  [{}] {} — ~{} tokens ({})", item.category, item.name, item.tokens, item.note);
            }
            for rec in rep.recommendations {
                println!("  ! {}", rec);
            }
        }
        Commands::AuditLog { limit } => {
            let store = resolve_store(cli.root, false)?;
            let entries = load_audit_log(&store, limit)?;
            for e in entries {
                println!("{} [{}] {}:{} ({}, {}ms) {}", e.timestamp, e.source, e.mcp, e.tool, e.status, e.duration_ms, e.detail);
            }
        }
        Commands::Sandbox { action, id, cmd } => {
            let store = resolve_store(cli.root, false)?;
            let res = run_sandbox_action(&store, &id, &action, cmd.as_deref())?;
            println!("{} [{}]\n{}", if res.ok { "✓".green() } else { "✗".red() }, res.action, res.output);
        }
        Commands::Registry { query, kind } => {
            let items = search_remote_registry(&query, &kind)?;
            for item in items {
                println!("  {} ({}) — {} [{}]", item.name.bold(), item.source, item.description, item.package);
            }
        }
        Commands::Team { action, project } => {
            let store = resolve_store(cli.root, false)?;
            let proj = project.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            match action.as_str() {
                "export" => {
                    let p = export_team_manifest(&store, &proj)?;
                    println!("{} Exported team manifest to {}", "✓".green(), p.display());
                }
                "import" => {
                    let n = import_team_manifest(&store, &proj)?;
                    println!("{} Imported {} item(s) from .specbox.toml", "✓".green(), n);
                }
                _ => anyhow::bail!("Unknown team action '{action}'. Use 'export' or 'import'."),
            }
        }
        Commands::Eval => {
            let store = resolve_store(cli.root, false)?;
            let results = run_eval_suite(&store)?;
            for r in &results {
                println!(
                    "{} {} ({}ms) — {}",
                    if r.passed { "✓".green() } else { "✗".red() },
                    r.name.bold(),
                    r.duration_ms,
                    r.detail
                );
            }
            if results.iter().any(|r| !r.passed) {
                std::process::exit(1);
            }
        }
        Commands::Workflow { id } => {
            let store = resolve_store(cli.root, false)?;
            let res = run_workflow_by_id(&store, &id)?;
            println!(
                "{} Workflow '{}' ({}ms, {} step(s))\n{}",
                if res.ok { "✓".green() } else { "✗".red() },
                res.name,
                res.total_duration_ms,
                res.steps.len(),
                res.final_output
            );
        }
        Commands::Telemetry => {
            let store = resolve_store(cli.root, false)?;
            let t = compute_telemetry(&store)?;
            println!(
                "Telemetry: {} calls ({} ok, {} err, {} denied) | avg={}ms, p95={}ms",
                t.total_calls, t.ok_count, t.error_count, t.denied_count, t.avg_latency_ms, t.p95_latency_ms
            );
            for m in t.by_mcp {
                println!(
                    "  {} — {} calls (ok={}, err={}, denied={}) avg={}ms p95={}ms",
                    m.mcp.bold(), m.calls, m.ok_count, m.error_count, m.denied_count, m.avg_latency_ms, m.p95_latency_ms
                );
            }
        }
        Commands::AutoProfile { project } => {
            let store = resolve_store(cli.root, false)?;
            let proj = project.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            match auto_switch_profile(&store, &proj)? {
                Some(p) => println!("{} Switched active profile to '{}'", "✓".green(), p),
                None => println!("No matching language profile found for {}", proj.display()),
            }
        }
        Commands::Models { pull } => {
            if let Some(m) = pull {
                let msg = pull_ollama_model(&m)?;
                println!("{} {}", "✓".green(), msg);
            } else {
                let rep = discover_local_models();
                for b in rep.backends {
                    println!("  {} ({}) — {}", b.name.bold(), b.endpoint, if b.running { b.detail.green() } else { b.detail.dimmed() });
                }
                for m in rep.models {
                    println!("    • [{}] {} {}", m.backend, m.name, m.size.unwrap_or_default());
                }
            }
        }
        Commands::Ask { prompt, provider, model, secret } => {
            let store = resolve_store(cli.root, false)?;
            let res = run_agent_prompt(&store, &AgentRunRequest {
                provider,
                model,
                endpoint: None,
                api_key_secret: secret,
                prompt,
                include_profile_context: true,
                max_turns: 4,
            })?;
            if !res.tool_calls_made.is_empty() {
                println!("Tools used: {}", res.tool_calls_made.join(", "));
            }
            println!("{}", res.response);
        }
        Commands::Compare { a, b } => {
            let store = resolve_store(cli.root, false)?;
            let cmp = compare_profiles(&store, &a, &b)?;
            println!("{} (~{} tok) vs {} (~{} tok) | delta: {:+} tok", cmp.profile_a, cmp.tokens_a, cmp.profile_b, cmp.tokens_b, cmp.token_delta);
            println!("  MCPs only in {}: {:?}", cmp.profile_a, cmp.mcps_only_in_a);
            println!("  MCPs only in {}: {:?}", cmp.profile_b, cmp.mcps_only_in_b);
        }
        Commands::Ci { max_tokens, strict, evals, sarif } => {
            let store = resolve_store(cli.root, false)?;
            let rep = run_ci_gate(&store, None, max_tokens, strict, evals)?;
            if sarif {
                println!("{}", serde_json::to_string_pretty(&rep.sarif)?);
            } else {
                for c in &rep.checks {
                    println!("{} {} — {}", if c.passed { "✓".green() } else { "✗".red() }, c.name, c.detail);
                }
            }
            if !rep.passed {
                std::process::exit(1);
            }
        }
        Commands::Scan { project } => {
            let proj = project.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            let rep = scan_project(&proj);
            println!("Scanned {}", rep.project_dir);
            println!("  Stacks: {:?}", rep.detected_stacks);
            println!("  Env keys: {:?}", rep.env_keys_found);
            println!("  Recommended MCPs: {:?}", rep.recommended_mcps);
            println!("  Recommended Rules: {:?}", rep.recommended_rules);
            println!("  Recommended Skills: {:?}", rep.recommended_skills);
        }
        Commands::Lint => {
            let store = resolve_store(cli.root, false)?;
            let rep = lint_rules_and_skills(&store)?;
            println!(
                "Lint: {} issue(s) | {} -> {} tokens (save ~{})",
                rep.issues.len(), rep.original_tokens, rep.compacted_tokens, rep.tokens_saved
            );
            for i in rep.issues {
                println!("  [{}] {} ({}): {}", i.severity, i.name, i.kind, i.message);
            }
        }
        Commands::Vault { action, file, passphrase } => {
            let store = resolve_store(cli.root, false)?;
            match action.as_str() {
                "export" => {
                    let n = export_encrypted_vault(&store, &passphrase, &file)?;
                    println!("{} Exported {} encrypted secret(s) to {}", "✓".green(), n, file.display());
                }
                "import" => {
                    let n = import_encrypted_vault(&store, &passphrase, &file)?;
                    println!("{} Imported {} secret(s) from {}", "✓".green(), n, file.display());
                }
                _ => anyhow::bail!("Unknown vault action '{action}'. Use 'export' or 'import'."),
            }
        }
        Commands::TeamAgents => {
            let store = resolve_store(cli.root, false)?;
            for a in load_managed_agents(&store)? {
                println!("  {} ({}) — {} [{}:{}]", a.name.bold(), a.id, a.role, a.provider, a.model);
            }
        }
        Commands::Task { title, prompt, agent } => {
            let store = resolve_store(cli.root, false)?;
            let created = create_agent_task(&store, title, prompt, agent)?;
            let done = run_agent_task(&store, &created.id)?;
            println!(
                "{} {} ({:?}, {}ms)\n{}",
                if matches!(done.status, specbox_core::TaskStatus::Completed) { "✓".green() } else { "✗".red() },
                done.title,
                done.status,
                done.duration_ms,
                done.output.unwrap_or_default()
            );
        }
        Commands::Tasks => {
            let store = resolve_store(cli.root, false)?;
            for t in load_agent_tasks(&store)? {
                println!("  [{}] {:?} — {} ({}ms)", t.id, t.status, t.title, t.duration_ms);
            }
        }
        Commands::RunQueue => {
            let store = resolve_store(cli.root, false)?;
            let done = run_all_queued_tasks(&store)?;
            println!("{} Executed {} queued task(s).", "✓".green(), done.len());
            for t in done {
                println!("  [{:?}] {} ({}ms)", t.status, t.title, t.duration_ms);
            }
        }
        Commands::Loop { goal, agent, max_iters, stop } => {
            let store = resolve_store(cli.root, false)?;
            let steps = run_continuous_goal_loop(&store, agent, &goal, max_iters, &stop)?;
            for t in &steps {
                println!("  [{}] {:?} ({}ms)\n{}", t.title, t.status, t.duration_ms, t.output.as_deref().unwrap_or(""));
            }
        }
        Commands::Ledger => {
            let store = resolve_store(cli.root, false)?;
            let led = specbox_core::compute_cost_ledger(&store)?;
            println!(
                "Ledger: {} task(s), {} tool call(s) | in={} out={} tokens | est. ${:.4}",
                led.total_tasks,
                led.total_tool_calls,
                led.total_input_tokens,
                led.total_output_tokens,
                led.total_est_cost_usd
            );
            for r in led.by_agent {
                println!(
                    "  {} [{}:{}] — {} task(s), in={} out={}, ${:.4}",
                    r.key, r.provider, r.model, r.tasks, r.est_input_tokens, r.est_output_tokens, r.est_cost_usd
                );
            }
        }
        Commands::SkillsPin => {
            let store = resolve_store(cli.root, false)?;
            let n = specbox_core::pin_all_skills(&store)?;
            println!("{} Pinned SHA-256 integrity hashes for {n} skill(s).", "✓".green());
        }
        Commands::SkillsVerify => {
            let store = resolve_store(cli.root, false)?;
            let rep = specbox_core::verify_skill_integrity(&store)?;
            println!(
                "Skills integrity: {} ok, {} modified, {} unpinned, {} missing",
                rep.ok_count, rep.modified_count, rep.unpinned_count, rep.missing_count
            );
            for it in rep.items {
                println!("  [{}] {}", it.status, it.name);
            }
        }
        Commands::Daemon { port } => {
            let root = cli.root.clone();
            let home = home_dir()?;
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
                if let Ok(store) = resolve_store(root.clone(), false) {
                    let _ = specbox_core::run_due_schedules(&store, &home);
                }
            });
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(server::run_server(cli.root, port))?;
        }
    }

    Ok(())
}

fn dir_signature(root: &std::path::Path) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    let watch_paths = [
        root.join("specbox.toml"),
        root.join("mcps.toml"),
        root.join("memory.toml"),
        root.join("secrets.toml"),
    ];
    for p in &watch_paths {
        if let Ok(meta) = fs::metadata(p) {
            if let Ok(mtime) = meta.modified() {
                p.hash(&mut hasher);
                mtime.hash(&mut hasher);
            }
        }
    }
    for sub in ["skills", "rules", "profiles"] {
        let dir = root.join(sub);
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Ok(meta) = fs::metadata(&path) {
                    if let Ok(mtime) = meta.modified() {
                        path.hash(&mut hasher);
                        mtime.hash(&mut hasher);
                    }
                }
            }
        }
    }
    hasher.finish()
}
