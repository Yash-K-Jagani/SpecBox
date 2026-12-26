use chrono::Utc;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

const CACHE_TTL: Duration = Duration::from_millis(500);

type CacheEntry<T> = (Instant, Option<SystemTime>, u64, T);

fn file_stamp(path: &Path) -> (Option<SystemTime>, u64) {
    match fs::metadata(path) {
        Ok(m) => (m.modified().ok(), m.len()),
        Err(_) => (None, 0),
    }
}

fn config_cache() -> &'static Mutex<HashMap<PathBuf, CacheEntry<GlobalConfig>>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, CacheEntry<GlobalConfig>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn mcps_cache() -> &'static Mutex<HashMap<PathBuf, CacheEntry<McpRegistry>>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, CacheEntry<McpRegistry>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn memory_cache() -> &'static Mutex<HashMap<PathBuf, CacheEntry<MemoryStore>>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, CacheEntry<MemoryStore>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn bundle_cache() -> &'static Mutex<HashMap<PathBuf, (Instant, ResolvedBundle)>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, (Instant, ResolvedBundle)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

type RulesCacheMap = HashMap<PathBuf, (Instant, Vec<RuleEntry>)>;

fn rules_cache() -> &'static Mutex<RulesCacheMap> {
    static CACHE: OnceLock<Mutex<RulesCacheMap>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

type SkillsCacheMap = HashMap<PathBuf, (Instant, Vec<SkillEntry>)>;

fn skills_cache() -> &'static Mutex<SkillsCacheMap> {
    static CACHE: OnceLock<Mutex<SkillsCacheMap>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn invalidate_derived(root: &Path) {
    if let Ok(mut g) = bundle_cache().lock() {
        g.remove(root);
    }
    if let Ok(mut g) = rules_cache().lock() {
        g.remove(root);
    }
    if let Ok(mut g) = skills_cache().lock() {
        g.remove(root);
    }
}

use crate::error::{Result, SpecBoxError};
use crate::models::{
    CustomTarget, GlobalConfig, McpRegistry, McpServer, MemoryEntry, MemoryScope, MemoryStore,
    Profile, ProjectConfig, ResolvedBundle, RuleEntry, SkillEntry, SyncState,
};
use crate::security::validate_safe_name;

/// Manages the canonical `~/.specbox/` directory and its configuration files.
#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    /// Returns the default SpecBox root directory (`~/.specbox`).
    pub fn default_root() -> Result<PathBuf> {
        let home = directories::BaseDirs::new()
            .map(|d| d.home_dir().to_path_buf())
            .ok_or(SpecBoxError::NoHomeDir)?;
        Ok(home.join(".specbox"))
    }

    /// Opens an existing SpecBox store at `root`, or returns `NotInitialized`.
    pub fn open(root: PathBuf) -> Result<Self> {
        if !root.join("specbox.toml").exists() {
            return Err(SpecBoxError::NotInitialized(root));
        }
        Ok(Self { root })
    }

    /// Opens the default SpecBox store (`~/.specbox`).
    pub fn open_default() -> Result<Self> {
        Self::open(Self::default_root()?)
    }

    /// Initializes a new SpecBox store at `root` (idempotent if already initialized).
    pub fn init(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(root.join("skills"))?;
        fs::create_dir_all(root.join("rules"))?;
        fs::create_dir_all(root.join("profiles"))?;

        let store = Self { root };

        if !store.config_path().exists() {
            store.save_config(&GlobalConfig::default())?;
        }
        if !store.mcps_path().exists() {
            store.save_mcps(&McpRegistry::default())?;
        }
        if !store.memory_path().exists() {
            store.save_memories(&MemoryStore::default())?;
        }
        let default_profile = store.profile_path("default");
        if !default_profile.exists() {
            store.save_profile(&Profile {
                name: "default".to_string(),
                description: Some("Default global profile".to_string()),
                ..Default::default()
            })?;
        }

        Ok(store)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn config_path(&self) -> PathBuf {
        self.root.join("specbox.toml")
    }

    pub fn mcps_path(&self) -> PathBuf {
        self.root.join("mcps.toml")
    }

    pub fn memory_path(&self) -> PathBuf {
        self.root.join("memory.toml")
    }

    pub fn skills_dir(&self) -> PathBuf {
        if let Ok(cfg) = self.load_config() {
            if let Some(dir) = cfg.central_skills_dir {
                if !dir.as_os_str().is_empty() {
                    return dir;
                }
            }
        }
        self.root.join("skills")
    }

    pub fn rules_dir(&self) -> PathBuf {
        self.root.join("rules")
    }

    pub fn profiles_dir(&self) -> PathBuf {
        self.root.join("profiles")
    }

    pub fn profile_path(&self, name: &str) -> PathBuf {
        self.profiles_dir().join(format!("{name}.toml"))
    }

    pub fn state_path(&self) -> PathBuf {
        self.root.join("state.json")
    }

    // --- Global Config ---

    pub fn load_config(&self) -> Result<GlobalConfig> {
        let path = self.config_path();
        if let Ok(guard) = config_cache().lock() {
            if let Some((at, _, _, val)) = guard.get(&path) {
                if at.elapsed() < CACHE_TTL {
                    return Ok(val.clone());
                }
            }
        }
        let (mtime, len) = file_stamp(&path);
        if let Ok(mut guard) = config_cache().lock() {
            if let Some((at, cm, cl, val)) = guard.get_mut(&path) {
                if *cm == mtime && *cl == len {
                    *at = Instant::now();
                    return Ok(val.clone());
                }
            }
        }
        let raw = fs::read_to_string(&path)?;
        let cfg: GlobalConfig = toml::from_str(&raw)?;
        if let Ok(mut guard) = config_cache().lock() {
            guard.insert(path, (Instant::now(), mtime, len, cfg.clone()));
        }
        Ok(cfg)
    }

    pub fn save_config(&self, cfg: &GlobalConfig) -> Result<()> {
        let path = self.config_path();
        let raw = toml::to_string_pretty(cfg)?;
        fs::write(&path, raw)?;
        let (mtime, len) = file_stamp(&path);
        if let Ok(mut guard) = config_cache().lock() {
            guard.insert(path, (Instant::now(), mtime, len, cfg.clone()));
        }
        invalidate_derived(&self.root);
        Ok(())
    }

    // --- Workspaces & Custom Targets ---

    pub fn list_workspaces(&self) -> Result<Vec<PathBuf>> {
        Ok(self.load_config()?.workspaces)
    }

    pub fn add_workspace(&self, path: PathBuf) -> Result<()> {
        if !path.is_dir() {
            return Err(SpecBoxError::InvalidConfig(format!(
                "workspace '{}' is not a directory",
                path.display()
            )));
        }
        let mut cfg = self.load_config()?;
        if !cfg.workspaces.contains(&path) {
            cfg.workspaces.push(path);
            self.save_config(&cfg)?;
        }
        Ok(())
    }

    pub fn remove_workspace(&self, path: &Path) -> Result<()> {
        let mut cfg = self.load_config()?;
        cfg.workspaces.retain(|w| w != path);
        self.save_config(&cfg)
    }

    pub fn add_custom_target(&self, custom: CustomTarget) -> Result<()> {
        let mut cfg = self.load_config()?;
        if cfg.custom_targets.iter().any(|c| c.id == custom.id) {
            return Err(SpecBoxError::AlreadyExists(format!(
                "custom target '{}'",
                custom.id
            )));
        }
        cfg.custom_targets.push(custom);
        self.save_config(&cfg)
    }

    pub fn set_custom_target_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        let mut cfg = self.load_config()?;
        let t = cfg
            .custom_targets
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or_else(|| SpecBoxError::NotFound(format!("custom target '{id}'")))?;
        t.enabled = enabled;
        self.save_config(&cfg)
    }

    pub fn remove_custom_target(&self, id: &str) -> Result<()> {
        let mut cfg = self.load_config()?;
        let before = cfg.custom_targets.len();
        cfg.custom_targets.retain(|c| c.id != id);
        if cfg.custom_targets.len() == before {
            return Err(SpecBoxError::NotFound(format!("custom target '{id}'")));
        }
        self.save_config(&cfg)
    }

    pub fn set_skill_targets(
        &self,
        name: &str,
        targets: Option<Vec<crate::models::TargetId>>,
    ) -> Result<()> {
        let mut cfg = self.load_config()?;
        match targets {
            Some(list) => {
                cfg.skill_targets.insert(name.to_string(), list);
            }
            None => {
                cfg.skill_targets.remove(name);
            }
        }
        self.save_config(&cfg)
    }

    pub fn set_rule_targets(
        &self,
        name: &str,
        targets: Option<Vec<crate::models::TargetId>>,
    ) -> Result<()> {
        let mut cfg = self.load_config()?;
        match targets {
            Some(list) => {
                cfg.rule_targets.insert(name.to_string(), list);
            }
            None => {
                cfg.rule_targets.remove(name);
            }
        }
        self.save_config(&cfg)
    }

    pub fn set_tool_enabled(&self, mcp: &str, tool: &str, enabled: bool) -> Result<()> {
        let key = format!("{mcp}:{tool}");
        let mut cfg = self.load_config()?;
        if enabled {
            cfg.disabled_tools.retain(|k| k != &key);
        } else if !cfg.disabled_tools.contains(&key) {
            cfg.disabled_tools.push(key);
        }
        self.save_config(&cfg)
    }

    // --- Sync State ---

    pub fn load_state(&self) -> Result<SyncState> {
        let path = self.state_path();
        if !path.exists() {
            return Ok(SyncState::default());
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn save_state(&self, state: &SyncState) -> Result<()> {
        let raw = serde_json::to_string_pretty(state)?;
        fs::write(self.state_path(), raw)?;
        Ok(())
    }

    // --- MCP Registry ---

    pub fn load_mcps(&self) -> Result<McpRegistry> {
        let path = self.mcps_path();
        if let Ok(guard) = mcps_cache().lock() {
            if let Some((at, _, _, val)) = guard.get(&path) {
                if at.elapsed() < CACHE_TTL {
                    return Ok(val.clone());
                }
            }
        }
        if !path.exists() {
            return Ok(McpRegistry::default());
        }
        let (mtime, len) = file_stamp(&path);
        if let Ok(mut guard) = mcps_cache().lock() {
            if let Some((at, cm, cl, val)) = guard.get_mut(&path) {
                if *cm == mtime && *cl == len {
                    *at = Instant::now();
                    return Ok(val.clone());
                }
            }
        }
        let raw = fs::read_to_string(&path)?;
        let reg: McpRegistry = toml::from_str(&raw)?;
        if let Ok(mut guard) = mcps_cache().lock() {
            guard.insert(path, (Instant::now(), mtime, len, reg.clone()));
        }
        Ok(reg)
    }

    pub fn save_mcps(&self, registry: &McpRegistry) -> Result<()> {
        let path = self.mcps_path();
        let raw = toml::to_string_pretty(registry)?;
        fs::write(&path, raw)?;
        let (mtime, len) = file_stamp(&path);
        if let Ok(mut guard) = mcps_cache().lock() {
            guard.insert(path, (Instant::now(), mtime, len, registry.clone()));
        }
        invalidate_derived(&self.root);
        Ok(())
    }

    pub fn upsert_mcp(&self, name: &str, server: McpServer) -> Result<()> {
        server.validate(name)?;
        let mut reg = self.load_mcps()?;
        reg.servers.insert(name.to_string(), server);
        self.save_mcps(&reg)
    }

    pub fn set_mcp_enabled(&self, name: &str, enabled: bool) -> Result<()> {
        let mut reg = self.load_mcps()?;
        let srv = reg
            .servers
            .get_mut(name)
            .ok_or_else(|| SpecBoxError::NotFound(format!("MCP '{name}'")))?;
        srv.enabled = enabled;
        self.save_mcps(&reg)
    }

    pub fn remove_mcp(&self, name: &str) -> Result<()> {
        let mut reg = self.load_mcps()?;
        if reg.servers.remove(name).is_none() {
            return Err(SpecBoxError::NotFound(format!("MCP '{name}'")));
        }
        self.save_mcps(&reg)
    }

    pub fn set_mcp_targets(&self, name: &str, targets: Option<Vec<crate::models::TargetId>>) -> Result<()> {
        let mut reg = self.load_mcps()?;
        let srv = reg
            .servers
            .get_mut(name)
            .ok_or_else(|| SpecBoxError::NotFound(format!("MCP '{name}'")))?;
        srv.targets = targets;
        self.save_mcps(&reg)
    }

    // --- Skills ---

    pub fn list_skills(&self) -> Result<Vec<SkillEntry>> {
        if let Ok(guard) = skills_cache().lock() {
            if let Some((at, val)) = guard.get(&self.root) {
                if at.elapsed() < CACHE_TTL {
                    return Ok(val.clone());
                }
            }
        }
        let dir = self.skills_dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut skills = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            let enabled = !path.join(".disabled").exists();
            let description = parse_skill_description(&path.join("SKILL.md"));
            skills.push(SkillEntry {
                name: name.to_string(),
                description,
                path,
                enabled,
            });
        }
        skills.sort_by(|a, b| a.name.cmp(&b.name));
        if let Ok(mut guard) = skills_cache().lock() {
            guard.insert(self.root.clone(), (Instant::now(), skills.clone()));
        }
        Ok(skills)
    }

    pub fn add_skill_from_dir(&self, name: &str, source_dir: &Path) -> Result<PathBuf> {
        validate_safe_name(name)?;
        if !source_dir.is_dir() {
            return Err(SpecBoxError::InvalidConfig(format!(
                "skill source '{}' is not a directory",
                source_dir.display()
            )));
        }
        let dest = self.skills_dir().join(name);
        if dest.exists() {
            return Err(SpecBoxError::AlreadyExists(format!("skill '{name}'")));
        }
        copy_dir_recursive(source_dir, &dest)?;
        invalidate_derived(&self.root);
        Ok(dest)
    }

    /// Copies all skills from the current `skills_dir()` into `new_dir` and updates `central_skills_dir`.
    pub fn migrate_skills_to_dir(&self, new_dir: PathBuf) -> Result<usize> {
        let old_dir = self.skills_dir();
        fs::create_dir_all(&new_dir)?;
        let mut moved = 0usize;
        if old_dir.exists() && old_dir != new_dir {
            for entry in fs::read_dir(&old_dir)?.flatten() {
                let src = entry.path();
                if src.is_dir() && src.join("SKILL.md").exists() {
                    let name = entry.file_name();
                    let dest = new_dir.join(&name);
                    if !dest.exists() {
                        copy_dir_recursive(&src, &dest)?;
                        moved += 1;
                    }
                }
            }
        }
        let mut cfg = self.load_config()?;
        cfg.central_skills_dir = Some(new_dir);
        self.save_config(&cfg)?;
        Ok(moved)
    }

    pub fn create_skill_template(&self, name: &str, description: Option<&str>) -> Result<PathBuf> {
        validate_safe_name(name)?;
        let dest = self.skills_dir().join(name);
        if dest.exists() {
            return Err(SpecBoxError::AlreadyExists(format!("skill '{name}'")));
        }
        fs::create_dir_all(&dest)?;
        let desc = description.unwrap_or("Describe when and how this skill should be used.");
        let content = format!("---\nname: {name}\ndescription: {desc}\n---\n\n# {name}\n\nInstructions go here.\n");
        fs::write(dest.join("SKILL.md"), content)?;
        invalidate_derived(&self.root);
        Ok(dest)
    }

    pub fn set_skill_enabled(&self, name: &str, enabled: bool) -> Result<()> {
        let dir = self.skills_dir().join(name);
        if !dir.is_dir() {
            return Err(SpecBoxError::NotFound(format!("skill '{name}'")));
        }
        let marker = dir.join(".disabled");
        if enabled {
            if marker.exists() {
                fs::remove_file(marker)?;
            }
        } else {
            fs::write(marker, "")?;
        }
        invalidate_derived(&self.root);
        Ok(())
    }

    pub fn remove_skill(&self, name: &str) -> Result<()> {
        let dir = self.skills_dir().join(name);
        if !dir.is_dir() {
            return Err(SpecBoxError::NotFound(format!("skill '{name}'")));
        }
        fs::remove_dir_all(dir)?;
        invalidate_derived(&self.root);
        Ok(())
    }

    pub fn read_skill_content(&self, name: &str) -> Result<String> {
        let path = self.skills_dir().join(name).join("SKILL.md");
        if !path.exists() {
            return Err(SpecBoxError::NotFound(format!("skill '{name}' SKILL.md")));
        }
        Ok(fs::read_to_string(path)?)
    }

    pub fn write_skill_content(&self, name: &str, content: &str) -> Result<()> {
        let dir = self.skills_dir().join(name);
        if !dir.is_dir() {
            return Err(SpecBoxError::NotFound(format!("skill '{name}'")));
        }
        fs::write(dir.join("SKILL.md"), content)?;
        invalidate_derived(&self.root);
        Ok(())
    }

    // --- Rules ---

    pub fn list_rules(&self) -> Result<Vec<RuleEntry>> {
        if let Ok(guard) = rules_cache().lock() {
            if let Some((at, val)) = guard.get(&self.root) {
                if at.elapsed() < CACHE_TTL {
                    return Ok(val.clone());
                }
            }
        }
        let dir = self.rules_dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut rules = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let (name, enabled) = if let Some(stripped) = stem.strip_suffix(".disabled") {
                (stripped.to_string(), false)
            } else {
                (stem.to_string(), true)
            };
            let content = fs::read_to_string(&path)?;
            rules.push(RuleEntry {
                name,
                content,
                enabled,
            });
        }
        rules.sort_by(|a, b| a.name.cmp(&b.name));
        if let Ok(mut guard) = rules_cache().lock() {
            guard.insert(self.root.clone(), (Instant::now(), rules.clone()));
        }
        Ok(rules)
    }

    pub fn upsert_rule(&self, name: &str, content: &str) -> Result<PathBuf> {
        validate_safe_name(name)?;
        let disabled_path = self.rules_dir().join(format!("{name}.disabled.md"));
        if disabled_path.exists() {
            fs::remove_file(disabled_path)?;
        }
        let path = self.rules_dir().join(format!("{name}.md"));
        fs::write(&path, content)?;
        invalidate_derived(&self.root);
        Ok(path)
    }

    pub fn set_rule_enabled(&self, name: &str, enabled: bool) -> Result<()> {
        let active = self.rules_dir().join(format!("{name}.md"));
        let disabled = self.rules_dir().join(format!("{name}.disabled.md"));
        if enabled {
            if disabled.exists() {
                fs::rename(disabled, active)?;
            } else if !active.exists() {
                return Err(SpecBoxError::NotFound(format!("rule '{name}'")));
            }
        } else if active.exists() {
            fs::rename(active, disabled)?;
        } else if !disabled.exists() {
            return Err(SpecBoxError::NotFound(format!("rule '{name}'")));
        }
        invalidate_derived(&self.root);
        Ok(())
    }

    pub fn remove_rule(&self, name: &str) -> Result<()> {
        let active = self.rules_dir().join(format!("{name}.md"));
        let disabled = self.rules_dir().join(format!("{name}.disabled.md"));
        if active.exists() {
            fs::remove_file(active)?;
            invalidate_derived(&self.root);
            Ok(())
        } else if disabled.exists() {
            fs::remove_file(disabled)?;
            invalidate_derived(&self.root);
            Ok(())
        } else {
            Err(SpecBoxError::NotFound(format!("rule '{name}'")))
        }
    }

    // --- Memory ---

    pub fn load_memories(&self) -> Result<MemoryStore> {
        let path = self.memory_path();
        if let Ok(guard) = memory_cache().lock() {
            if let Some((at, _, _, val)) = guard.get(&path) {
                if at.elapsed() < CACHE_TTL {
                    return Ok(val.clone());
                }
            }
        }
        if !path.exists() {
            return Ok(MemoryStore::default());
        }
        let (mtime, len) = file_stamp(&path);
        if let Ok(mut guard) = memory_cache().lock() {
            if let Some((at, cm, cl, val)) = guard.get_mut(&path) {
                if *cm == mtime && *cl == len {
                    *at = Instant::now();
                    return Ok(val.clone());
                }
            }
        }
        let raw = fs::read_to_string(&path)?;
        let mem: MemoryStore = toml::from_str(&raw)?;
        if let Ok(mut guard) = memory_cache().lock() {
            guard.insert(path, (Instant::now(), mtime, len, mem.clone()));
        }
        Ok(mem)
    }

    pub fn save_memories(&self, store: &MemoryStore) -> Result<()> {
        let path = self.memory_path();
        let raw = toml::to_string_pretty(store)?;
        fs::write(&path, raw)?;
        let (mtime, len) = file_stamp(&path);
        if let Ok(mut guard) = memory_cache().lock() {
            guard.insert(path, (Instant::now(), mtime, len, store.clone()));
        }
        invalidate_derived(&self.root);
        Ok(())
    }

    pub fn add_memory(
        &self,
        title: String,
        content: String,
        scope: MemoryScope,
        project: Option<String>,
        tags: Vec<String>,
    ) -> Result<MemoryEntry> {
        let mut store = self.load_memories()?;
        let id = slugify(&title);
        let entry = MemoryEntry {
            id: unique_memory_id(&store.entries, &id),
            title,
            content,
            scope,
            project,
            tags,
            enabled: true,
            updated_at: Utc::now(),
        };
        store.entries.push(entry.clone());
        self.save_memories(&store)?;
        Ok(entry)
    }

    pub fn remove_memory(&self, id: &str) -> Result<()> {
        let mut store = self.load_memories()?;
        let before = store.entries.len();
        store.entries.retain(|e| e.id != id);
        if store.entries.len() == before {
            return Err(SpecBoxError::NotFound(format!("memory '{id}'")));
        }
        self.save_memories(&store)
    }

    // --- Profiles ---

    pub fn list_profiles(&self) -> Result<Vec<Profile>> {
        let dir = self.profiles_dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut profiles: Vec<Profile> = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("toml") {
                continue;
            }
            let raw = fs::read_to_string(path)?;
            profiles.push(toml::from_str(&raw)?);
        }
        profiles.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(profiles)
    }

    pub fn load_profile(&self, name: &str) -> Result<Profile> {
        let path = self.profile_path(name);
        if !path.exists() {
            return Err(SpecBoxError::NotFound(format!("profile '{name}'")));
        }
        let raw = fs::read_to_string(path)?;
        Ok(toml::from_str(&raw)?)
    }

    pub fn save_profile(&self, profile: &Profile) -> Result<()> {
        let raw = toml::to_string_pretty(profile)?;
        fs::write(self.profile_path(&profile.name), raw)?;
        invalidate_derived(&self.root);
        Ok(())
    }

    pub fn set_active_profile(&self, name: &str) -> Result<()> {
        let _ = self.load_profile(name)?;
        let mut cfg = self.load_config()?;
        cfg.active_profile = name.to_string();
        self.save_config(&cfg)
    }

    /// Resolves the active profile (plus optional `.specbox.toml` in `project_dir`) into a bundle.
    pub fn resolve_bundle(&self, project_dir: Option<&Path>) -> Result<ResolvedBundle> {
        if project_dir.is_none() {
            if let Ok(guard) = bundle_cache().lock() {
                if let Some((at, val)) = guard.get(&self.root) {
                    if at.elapsed() < CACHE_TTL {
                        return Ok(val.clone());
                    }
                }
            }
        }
        let cfg = self.load_config()?;
        let project_cfg = project_dir.and_then(|dir| {
            let p = dir.join(".specbox.toml");
            fs::read_to_string(p).ok().and_then(|raw| toml::from_str::<ProjectConfig>(&raw).ok())
        });

        let profile_name = project_cfg
            .as_ref()
            .and_then(|p| p.profile.clone())
            .unwrap_or(cfg.active_profile);
        let profile = self.load_profile(&profile_name)?;

        let all_mcps = self.load_mcps()?.servers;
        let mut mcps = BTreeMap::new();
        for (name, srv) in all_mcps {
            if !srv.enabled {
                continue;
            }
            let in_profile = profile
                .mcps
                .as_ref()
                .is_none_or(|list| list.contains(&name));
            let in_project = project_cfg
                .as_ref()
                .is_some_and(|p| p.mcps.contains(&name));
            if in_profile || in_project {
                mcps.insert(name, srv);
            }
        }

        let skills = self
            .list_skills()?
            .into_iter()
            .filter(|s| {
                if !s.enabled {
                    return false;
                }
                let in_profile = profile
                    .skills
                    .as_ref()
                    .is_none_or(|list| list.contains(&s.name));
                let in_project = project_cfg
                    .as_ref()
                    .is_some_and(|p| p.skills.contains(&s.name));
                in_profile || in_project
            })
            .collect();

        let rules = self
            .list_rules()?
            .into_iter()
            .filter(|r| {
                if !r.enabled {
                    return false;
                }
                let in_profile = profile
                    .rules
                    .as_ref()
                    .is_none_or(|list| list.contains(&r.name));
                let in_project = project_cfg
                    .as_ref()
                    .is_some_and(|p| p.rules.contains(&r.name));
                in_profile || in_project
            })
            .collect();

        let project_str = project_dir.map(|p| p.to_string_lossy().to_string());
        let memories = self
            .load_memories()?
            .entries
            .into_iter()
            .filter(|m| {
                if !m.enabled {
                    return false;
                }
                let scope_ok = match m.scope {
                    MemoryScope::Global => true,
                    MemoryScope::Project => match (&m.project, &project_str) {
                        (Some(mp), Some(cur)) => mp == cur,
                        (None, _) => true,
                        _ => false,
                    },
                };
                let tag_ok = profile.memory_tags.as_ref().is_none_or(|tags| {
                    m.tags.iter().any(|t| tags.contains(t))
                });
                scope_ok && tag_ok
            })
            .collect();

        let bundle = ResolvedBundle {
            profile_name,
            mcps,
            skills,
            rules,
            memories,
        };
        if project_dir.is_none() {
            if let Ok(mut guard) = bundle_cache().lock() {
                guard.insert(self.root.clone(), (Instant::now(), bundle.clone()));
            }
        }
        Ok(bundle)
    }
}

pub fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in walkdir::WalkDir::new(src) {
        let entry = entry.map_err(std::io::Error::other)?;
        let rel = entry
            .path()
            .strip_prefix(src)
            .map_err(std::io::Error::other)?;
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn parse_skill_description(skill_md: &Path) -> Option<String> {
    let content = fs::read_to_string(skill_md).ok()?;
    let rest = content.strip_prefix("---")?;
    let end = rest.find("---")?;
    let frontmatter = &rest[..end];
    for line in frontmatter.lines() {
        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix("description:") {
            let cleaned = val.trim().trim_matches('"').trim_matches('\'');
            if !cleaned.is_empty() {
                return Some(cleaned.to_string());
            }
        }
    }
    None
}

fn slugify(input: &str) -> String {
    let s: String = input
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let trimmed = s.trim_matches('-');
    if trimmed.is_empty() {
        "memory".to_string()
    } else {
        trimmed.to_string()
    }
}

fn unique_memory_id(existing: &[MemoryEntry], base: &str) -> String {
    if !existing.iter().any(|e| e.id == base) {
        return base.to_string();
    }
    let mut n = 2;
    loop {
        let candidate = format!("{base}-{n}");
        if !existing.iter().any(|e| e.id == candidate) {
            return candidate;
        }
        n += 1;
    }
}
