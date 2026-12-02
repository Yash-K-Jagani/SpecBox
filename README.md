# SpecBox

**SpecBox** is a unified Rust manager for AI **MCP servers**, **skills (`SKILL.md`)**, **rules & profiles**, **persistent memory**, and **OS keyring secrets**—syncing safely from a single `~/.specbox/` source of truth to all your AI clients.

## Supported Targets

| Target | MCP Config | Skills | Rules & Memory |
| --- | --- | --- | --- |
| **Antigravity** | `~/.gemini/antigravity/mcp_config.json` | `~/.gemini/antigravity/skills/` | `~/.gemini/GEMINI.md` |
| **Claude Code** | `~/.claude.json` | `~/.claude/skills/` | `~/.claude/CLAUDE.md` |
| **Claude Desktop** | `%APPDATA%\Claude\claude_desktop_config.json` (Win) / `~/Library/Application Support/Claude/...` (macOS) | — | — |
| **Cursor** | `~/.cursor/mcp.json` | `~/.cursor/skills/` | `~/.cursor/rules/specbox.mdc` |
| **OpenCode CLI** | `~/.config/opencode/opencode.json` | `~/.config/opencode/skills/` | `~/.config/opencode/AGENTS.md` |
| **Codex** | `~/.codex/config.toml` | `~/.codex/skills/` | `~/.codex/AGENTS.md` |

SpecBox uses **non-destructive merging**:
- Manual MCP entries you added outside SpecBox are preserved.
- Rules and memory are written inside `<!-- specbox:start -->` ... `<!-- specbox:end -->` markers so your own notes are never overwritten.
- Secrets are stored in your OS keyring (Windows Credential Manager / macOS Keychain / Linux Secret Service) and referenced via `${secret:KEY_NAME}` in `mcps.toml`.

## Workspace Layout

- `crates/specbox-core` — Shared Rust engine (store, models, adapters, sync, import, doctor, keyring secrets)
- `crates/specbox-cli` — `specbox` CLI binary
- `crates/specbox-app` — Tauri v2 desktop app wrapping `specbox-core`

## Quick Start (CLI)

```powershell
# Initialize ~/.specbox/
cargo run -p specbox-cli -- init

# Import existing MCPs & skills from installed AI clients
cargo run -p specbox-cli -- import

# Store a secret in the OS keyring
cargo run -p specbox-cli -- secret set GITHUB_TOKEN ghp_xxx

# Add an MCP server referencing that secret
cargo run -p specbox-cli -- mcp add github --command npx --arg -y --arg @modelcontextprotocol/server-github --env GITHUB_TOKEN='${secret:GITHUB_TOKEN}'

# Add a rule & a memory entry
cargo run -p specbox-cli -- rule add style --content "Keep responses concise and cite file paths."
cargo run -p specbox-cli -- memory add "Preferred Stack" "Use Rust for CLI and systems tooling." --tag prefs

# Preview and apply sync
cargo run -p specbox-cli -- sync --dry-run
cargo run -p specbox-cli -- sync

# Check target paths & MCP binaries
cargo run -p specbox-cli -- doctor
```

To install the CLI globally:
```powershell
cargo install --path crates/specbox-cli
```

## Desktop App (Tauri v2)

```powershell
cargo run -p specbox-app
```

## Per-Project Overrides

Run `specbox project init --profile work` in a repository root to create `.specbox.toml` and override the active profile or add project-specific MCPs, skills, and rules.
