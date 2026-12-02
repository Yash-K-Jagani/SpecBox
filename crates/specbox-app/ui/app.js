const invoke = (cmd, args = {}) => window.__TAURI__.core.invoke(cmd, args);

let activeTab = "overview";

const TAB_META = {
  overview: ["Overview", "Unified control plane for AI MCPs, skills, configs, and memory"],
  mcps: ["MCP Servers", "Central registry synced to all enabled AI clients"],
  skills: ["Skills", "Reusable SKILL.md bundles linked across clients"],
  rules: ["Rules", "Shared instructions injected via managed markdown blocks"],
  memory: ["Memory", "Persistent facts and context synced across AI tools"],
  profiles: ["Profiles", "Switch between work, personal, and project presets"],
  targets: ["Targets", "Enable or disable supported AI client adapters"],
  secrets: ["Secrets", "OS keyring credentials referenced via ${secret:KEY}"],
  doctor: ["Doctor", "Check target config paths and MCP command availability"],
};

function showToast(msg) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(el._timer);
  el._timer = setTimeout(() => el.classList.add("hidden"), 4500);
}

function esc(str) {
  return String(str ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

async function render() {
  const [title, sub] = TAB_META[activeTab];
  document.getElementById("page-title").textContent = title;
  document.getElementById("page-subtitle").textContent = sub;

  const status = await invoke("get_status");
  document.getElementById("profile-pill").textContent = `profile: ${status.active_profile}`;

  const content = document.getElementById("content");
  if (!status.initialized) {
    content.innerHTML = `
      <div class="card">
        <h3>SpecBox is not initialized yet</h3>
        <p class="muted" style="margin: 8px 0 14px;">Store path: ${esc(status.store_path)}</p>
        <button class="btn primary" id="btn-init">Initialize ~/.specbox</button>
      </div>`;
    document.getElementById("btn-init").onclick = async () => {
      await invoke("init_store");
      showToast("Initialized ~/.specbox");
      render();
    };
    return;
  }

  if (activeTab === "overview") return renderOverview(content, status);
  if (activeTab === "mcps") return renderMcps(content);
  if (activeTab === "skills") return renderSkills(content);
  if (activeTab === "rules") return renderRules(content);
  if (activeTab === "memory") return renderMemory(content);
  if (activeTab === "profiles") return renderProfiles(content, status.active_profile);
  if (activeTab === "targets") return renderTargets(content);
  if (activeTab === "secrets") return renderSecrets(content);
  if (activeTab === "doctor") return renderDoctor(content);
}

function renderOverview(el, s) {
  el.innerHTML = `
    <div class="grid">
      <div class="card"><div class="stat-label">Active MCPs</div><div class="stat-value">${s.mcp_count}</div></div>
      <div class="card"><div class="stat-label">Active Skills</div><div class="stat-value">${s.skill_count}</div></div>
      <div class="card"><div class="stat-label">Active Rules</div><div class="stat-value">${s.rule_count}</div></div>
      <div class="card"><div class="stat-label">Memory Entries</div><div class="stat-value">${s.memory_count}</div></div>
    </div>
    <div class="card">
      <div class="row-title">Store Location</div>
      <div class="row-sub">${esc(s.store_path)}</div>
      <div class="row-sub" style="margin-top:8px;">Enabled Targets: ${esc(s.targets.join(", "))}</div>
      <div class="row-sub" style="margin-top:4px;">Last Sync: ${esc(s.last_sync || "Never")}</div>
    </div>`;
}

async function renderMcps(el) {
  const mcps = await invoke("list_mcps");
  const rows = Object.entries(mcps).map(([name, srv]) => {
    const endpoint = srv.url || [srv.command, ...(srv.args || [])].join(" ");
    return `
      <div class="row">
        <div>
          <div class="row-title">${esc(name)} <span class="badge ${srv.enabled ? "ok" : "warn"}">${srv.enabled ? "enabled" : "disabled"}</span></div>
          <div class="row-sub">${esc(endpoint)}</div>
        </div>
        <div class="row-actions">
          <button class="btn" data-check-mcp="${esc(name)}">Check</button>
          <button class="btn" data-toggle-mcp="${esc(name)}" data-enabled="${!srv.enabled}">${srv.enabled ? "Disable" : "Enable"}</button>
          <button class="btn danger" data-del-mcp="${esc(name)}">Remove</button>
        </div>
      </div>`;
  }).join("");

  el.innerHTML = `
    <div class="form-card">
      <div class="row-title">Add MCP Server</div>
      <div class="form-row">
        <input id="mcp-name" placeholder="Name (e.g. github)" />
        <input id="mcp-cmd" placeholder="Command (e.g. npx) — or leave blank for URL" />
        <input id="mcp-args" placeholder="Args (space-separated)" />
        <input id="mcp-url" placeholder="Remote URL (optional)" />
        <button id="mcp-add" class="btn primary">Add MCP</button>
      </div>
    </div>
    <div class="list">${rows || '<p class="muted">No MCP servers configured yet.</p>'}</div>`;

  document.getElementById("mcp-add").onclick = async () => {
    const name = document.getElementById("mcp-name").value.trim();
    const command = document.getElementById("mcp-cmd").value.trim() || null;
    const argsRaw = document.getElementById("mcp-args").value.trim();
    const args = argsRaw ? argsRaw.split(/\s+/) : [];
    const url = document.getElementById("mcp-url").value.trim() || null;
    if (!name) return showToast("Name is required");
    try {
      await invoke("upsert_mcp", { name, command, args, url, description: null });
      showToast(`Saved MCP '${name}'`);
      render();
    } catch (e) { showToast(String(e)); }
  };

  el.querySelectorAll("[data-check-mcp]").forEach((b) => {
    b.onclick = async () => {
      b.disabled = true;
      b.textContent = "Checking...";
      try {
        const res = await invoke("check_mcp", { name: b.dataset.checkMcp });
        showToast(`${res.ok ? "✓" : "✗"} ${res.name} (${res.latency_ms}ms): ${res.detail}`);
      } catch (e) { showToast(String(e)); }
      b.disabled = false;
      b.textContent = "Check";
    };
  });
  el.querySelectorAll("[data-toggle-mcp]").forEach((b) => {
    b.onclick = async () => {
      await invoke("set_mcp_enabled", { name: b.dataset.toggleMcp, enabled: b.dataset.enabled === "true" });
      render();
    };
  });
  el.querySelectorAll("[data-del-mcp]").forEach((b) => {
    b.onclick = async () => {
      await invoke("remove_mcp", { name: b.dataset.delMcp });
      showToast(`Removed MCP '${b.dataset.delMcp}'`);
      render();
    };
  });
}

async function renderSkills(el) {
  const skills = await invoke("list_skills");
  const rows = skills.map((s) => `
    <div class="row">
      <div>
        <div class="row-title">${esc(s.name)} <span class="badge ${s.enabled ? "ok" : "warn"}">${s.enabled ? "enabled" : "disabled"}</span></div>
        <div class="row-sub">${esc(s.description || s.path)}</div>
      </div>
      <div class="row-actions">
        <button class="btn" data-toggle-skill="${esc(s.name)}" data-enabled="${!s.enabled}">${s.enabled ? "Disable" : "Enable"}</button>
        <button class="btn danger" data-del-skill="${esc(s.name)}">Remove</button>
      </div>
    </div>`).join("");

  el.innerHTML = `
    <div class="form-card">
      <div class="row-title">Create Skill Template</div>
      <div class="form-row">
        <input id="skill-name" placeholder="Skill name (e.g. rust-review)" />
        <input id="skill-desc" placeholder="Description" />
        <button id="skill-add" class="btn primary">Create Skill</button>
      </div>
    </div>
    <div class="list">${rows || '<p class="muted">No skills found.</p>'}</div>`;

  document.getElementById("skill-add").onclick = async () => {
    const name = document.getElementById("skill-name").value.trim();
    const description = document.getElementById("skill-desc").value.trim() || null;
    if (!name) return showToast("Skill name is required");
    try {
      await invoke("create_skill", { name, description });
      showToast(`Created skill '${name}'`);
      render();
    } catch (e) { showToast(String(e)); }
  };

  el.querySelectorAll("[data-toggle-skill]").forEach((b) => {
    b.onclick = async () => {
      await invoke("set_skill_enabled", { name: b.dataset.toggleSkill, enabled: b.dataset.enabled === "true" });
      render();
    };
  });
  el.querySelectorAll("[data-del-skill]").forEach((b) => {
    b.onclick = async () => {
      await invoke("remove_skill", { name: b.dataset.delSkill });
      showToast(`Removed skill '${b.dataset.delSkill}'`);
      render();
    };
  });
}

async function renderRules(el) {
  const rules = await invoke("list_rules");
  const rows = rules.map((r) => `
    <div class="row">
      <div>
        <div class="row-title">${esc(r.name)} <span class="badge ${r.enabled ? "ok" : "warn"}">${r.enabled ? "enabled" : "disabled"}</span></div>
        <div class="row-sub">${esc(r.content)}</div>
      </div>
      <div class="row-actions">
        <button class="btn" data-toggle-rule="${esc(r.name)}" data-enabled="${!r.enabled}">${r.enabled ? "Disable" : "Enable"}</button>
        <button class="btn danger" data-del-rule="${esc(r.name)}">Remove</button>
      </div>
    </div>`).join("");

  el.innerHTML = `
    <div class="form-card">
      <div class="row-title">Add / Update Rule</div>
      <input id="rule-name" placeholder="Rule name (e.g. coding-style)" />
      <textarea id="rule-body" placeholder="Markdown rule content..."></textarea>
      <div><button id="rule-add" class="btn primary">Save Rule</button></div>
    </div>
    <div class="list">${rows || '<p class="muted">No rules configured yet.</p>'}</div>`;

  document.getElementById("rule-add").onclick = async () => {
    const name = document.getElementById("rule-name").value.trim();
    const content = document.getElementById("rule-body").value;
    if (!name || !content.trim()) return showToast("Rule name and content required");
    await invoke("upsert_rule", { name, content });
    showToast(`Saved rule '${name}'`);
    render();
  };

  el.querySelectorAll("[data-toggle-rule]").forEach((b) => {
    b.onclick = async () => {
      await invoke("set_rule_enabled", { name: b.dataset.toggleRule, enabled: b.dataset.enabled === "true" });
      render();
    };
  });
  el.querySelectorAll("[data-del-rule]").forEach((b) => {
    b.onclick = async () => {
      await invoke("remove_rule", { name: b.dataset.delRule });
      showToast(`Removed rule '${b.dataset.delRule}'`);
      render();
    };
  });
}

async function renderMemory(el) {
  const memories = await invoke("list_memories");
  const rows = memories.map((m) => `
    <div class="row">
      <div>
        <div class="row-title">${esc(m.title)} <span class="badge">${esc(m.id)}</span></div>
        <div class="row-sub">${esc(m.content)}</div>
      </div>
      <div class="row-actions">
        <button class="btn danger" data-del-mem="${esc(m.id)}">Remove</button>
      </div>
    </div>`).join("");

  el.innerHTML = `
    <div class="form-card">
      <div class="row-title">Add Memory</div>
      <div class="form-row">
        <input id="mem-title" placeholder="Title (e.g. Preferred Stack)" />
        <input id="mem-tags" placeholder="Tags (comma-separated)" />
      </div>
      <textarea id="mem-content" placeholder="Fact or preference to remember across AI tools..."></textarea>
      <div><button id="mem-add" class="btn primary">Add Memory</button></div>
    </div>
    <div class="list">${rows || '<p class="muted">No memory entries yet.</p>'}</div>`;

  document.getElementById("mem-add").onclick = async () => {
    const title = document.getElementById("mem-title").value.trim();
    const content = document.getElementById("mem-content").value.trim();
    const tags = document.getElementById("mem-tags").value.split(",").map((s) => s.trim()).filter(Boolean);
    if (!title || !content) return showToast("Title and content required");
    await invoke("add_memory", { title, content, tags });
    showToast(`Added memory '${title}'`);
    render();
  };

  el.querySelectorAll("[data-del-mem]").forEach((b) => {
    b.onclick = async () => {
      await invoke("remove_memory", { id: b.dataset.delMem });
      render();
    };
  });
}

async function renderProfiles(el, active) {
  const profiles = await invoke("list_profiles");
  const parseCsv = (val) => {
    const t = val.trim();
    if (!t || t === "*") return null;
    return t.split(",").map((s) => s.trim()).filter(Boolean);
  };
  const fmtCsv = (arr) => (arr ? arr.join(", ") : "*");

  const rows = profiles.map((p) => `
    <div class="card" style="margin-bottom: 10px;">
      <div class="row" style="border:none;padding:0 0 10px 0;">
        <div>
          <div class="row-title">${esc(p.name)} ${p.name === active ? '<span class="badge ok">active</span>' : ""}</div>
          <div class="row-sub">${esc(p.description || "")}</div>
        </div>
        <div class="row-actions">
          ${p.name === active ? "" : `<button class="btn primary" data-use-profile="${esc(p.name)}">Activate</button>`}
          <button class="btn" data-save-profile="${esc(p.name)}">Save Scope</button>
        </div>
      </div>
      <div class="form-row">
        <input data-prof-mcps="${esc(p.name)}" value="${esc(fmtCsv(p.mcps))}" placeholder="MCPs (* for all, or comma-separated)" />
        <input data-prof-skills="${esc(p.name)}" value="${esc(fmtCsv(p.skills))}" placeholder="Skills (* for all)" />
        <input data-prof-rules="${esc(p.name)}" value="${esc(fmtCsv(p.rules))}" placeholder="Rules (* for all)" />
        <input data-prof-tags="${esc(p.name)}" value="${esc(fmtCsv(p.memory_tags))}" placeholder="Memory tags (* for all)" />
      </div>
    </div>`).join("");

  el.innerHTML = `
    <div class="form-card">
      <div class="row-title">Create Profile</div>
      <div class="form-row">
        <input id="prof-name" placeholder="Profile name (e.g. work)" />
        <input id="prof-desc" placeholder="Description" />
        <button id="prof-add" class="btn primary">Create</button>
      </div>
    </div>
    <div>${rows}</div>`;

  document.getElementById("prof-add").onclick = async () => {
    const name = document.getElementById("prof-name").value.trim();
    const description = document.getElementById("prof-desc").value.trim() || null;
    if (!name) return showToast("Profile name required");
    await invoke("create_profile", { name, description });
    showToast(`Created profile '${name}'`);
    render();
  };

  el.querySelectorAll("[data-use-profile]").forEach((b) => {
    b.onclick = async () => {
      await invoke("set_active_profile", { name: b.dataset.useProfile });
      showToast(`Switched to profile '${b.dataset.useProfile}'`);
      render();
    };
  });

  el.querySelectorAll("[data-save-profile]").forEach((b) => {
    b.onclick = async () => {
      const name = b.dataset.saveProfile;
      const mcps = parseCsv(el.querySelector(`[data-prof-mcps="${name}"]`).value);
      const skills = parseCsv(el.querySelector(`[data-prof-skills="${name}"]`).value);
      const rules = parseCsv(el.querySelector(`[data-prof-rules="${name}"]`).value);
      const memoryTags = parseCsv(el.querySelector(`[data-prof-tags="${name}"]`).value);
      await invoke("update_profile", { name, mcps, skills, rules, memoryTags });
      showToast(`Updated scope for profile '${name}'`);
      render();
    };
  });
}

async function renderTargets(el) {
  const targets = await invoke("list_targets");
  el.innerHTML = `<div class="list">${targets.map((t) => `
    <div class="row">
      <div>
        <div class="row-title">${esc(t.display_name)} <span class="badge ${t.enabled ? "ok" : "warn"}">${t.enabled ? "enabled" : "disabled"}</span></div>
        <div class="row-sub">${esc(t.slug)}</div>
      </div>
      <div class="row-actions">
        <button class="btn" data-toggle-target="${esc(t.id)}" data-enabled="${!t.enabled}">${t.enabled ? "Disable" : "Enable"}</button>
      </div>
    </div>`).join("")}</div>`;

  el.querySelectorAll("[data-toggle-target]").forEach((b) => {
    b.onclick = async () => {
      await invoke("set_target_enabled", { target: b.dataset.toggleTarget, enabled: b.dataset.enabled === "true" });
      render();
    };
  });
}

async function renderSecrets(el) {
  const keys = await invoke("list_secrets");
  const rows = keys.map((k) => `
    <div class="row">
      <div>
        <div class="row-title">${esc(k)}</div>
        <div class="row-sub">Reference in MCP env/headers as <code>\${secret:${esc(k)}}</code></div>
      </div>
      <div class="row-actions">
        <button class="btn danger" data-del-secret="${esc(k)}">Remove</button>
      </div>
    </div>`).join("");

  el.innerHTML = `
    <div class="form-card">
      <div class="row-title">Store Secret in OS Keyring</div>
      <div class="form-row">
        <input id="sec-key" placeholder="Key name (e.g. GITHUB_TOKEN)" />
        <input id="sec-val" type="password" placeholder="Secret value" />
        <button id="sec-save" class="btn primary">Save Secret</button>
      </div>
    </div>
    <div class="list">${rows || '<p class="muted">No secrets stored yet.</p>'}</div>`;

  document.getElementById("sec-save").onclick = async () => {
    const key = document.getElementById("sec-key").value.trim();
    const value = document.getElementById("sec-val").value;
    if (!key || !value) return showToast("Key and value are required");
    try {
      await invoke("save_secret", { key, value });
      showToast(`Stored secret '${key}' in OS keyring`);
      render();
    } catch (e) { showToast(String(e)); }
  };

  el.querySelectorAll("[data-del-secret]").forEach((b) => {
    b.onclick = async () => {
      await invoke("delete_secret", { key: b.dataset.delSecret });
      showToast(`Removed secret '${b.dataset.delSecret}'`);
      render();
    };
  });
}

async function renderDoctor(el) {
  const checks = await invoke("run_doctor");
  el.innerHTML = `<div class="list">${checks.map((c) => `
    <div class="row">
      <div>
        <div class="row-title">[${esc(c.category)}] ${esc(c.name)}</div>
        <div class="row-sub">${esc(c.detail)}</div>
      </div>
      <span class="badge ${c.ok ? "ok" : "warn"}">${c.ok ? "OK" : "Check"}</span>
    </div>`).join("")}</div>`;
}

document.querySelectorAll(".nav-item").forEach((btn) => {
  btn.onclick = () => {
    document.querySelectorAll(".nav-item").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");
    activeTab = btn.dataset.tab;
    render();
  };
});

document.getElementById("btn-sync").onclick = async () => {
  try {
    const res = await invoke("sync_now", { dryRun: false });
    showToast(`Synced profile '${res.profile_name}' across ${res.targets.length} target(s)`);
    render();
  } catch (e) { showToast(String(e)); }
};

document.getElementById("btn-dry-run").onclick = async () => {
  try {
    const res = await invoke("sync_now", { dryRun: true });
    const changed = res.targets.filter((t) => t.mcp_changed || t.instructions_changed).length;
    showToast(`[Dry Run] ${changed} of ${res.targets.length} target(s) would be updated`);
  } catch (e) { showToast(String(e)); }
};

document.getElementById("btn-import").onclick = async () => {
  try {
    const res = await invoke("import_targets");
    showToast(`Imported ${res.imported_mcps} MCP(s) and ${res.imported_skills} skill(s)`);
    render();
  } catch (e) { showToast(String(e)); }
};

render();
