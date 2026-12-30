/* rust_practice Web Studio — frontend powered by the Rust WASM core. */
(() => {
  'use strict';

  const PLAYGROUND_URL = 'https://play.rust-lang.org/execute';
  const REPO_BLOB_BASE = 'https://github.com/8k88fy6gwf-blip/rust_practice/blob/master/';
  const REPO_URL = 'https://github.com/8k88fy6gwf-blip/rust_practice';

  const LS = {
    solved: 'rp_web_solved_v1',
    drafts: 'rp_web_drafts_v1',
    study: 'rp_web_study_v1',
    last: 'rp_web_last_project_v1',
  };

  const TIERS = [
    { id: 'all', short: 'All', full: 'All Tiers', count: 200 },
    { id: 'tier0', short: 'T0 · Ramp', full: 'Tier 0 — Absolute Beginner & Fluency Ramp' },
    { id: 'tier1', short: 'T1 · Found.', full: 'Tier 1 — Educational Foundations' },
    { id: 'tier2', short: 'T2 · Prod.', full: 'Tier 2 — Production Architecture & Async' },
    { id: 'tier3', short: 'T3 · Domain', full: 'Tier 3 — Interop, WASM, Data, Embedded & Security' },
    { id: 'tier4', short: 'T4 · Unsafe', full: 'Tier 4 — Advanced Systems, unsafe & Internals' },
    { id: 'tier5', short: 'T5 · Grand', full: 'Tier 5 — Grandmaster Challenges' },
    { id: 'tier_god', short: 'Tier God', full: 'Tier God — Frontier of Technology & Knowledge' },
    { id: 'lc', short: 'LeetCode', full: 'LeetCode Tier — Competitive Mastery' },
    { id: 'alg', short: 'Alg HoF', full: 'Algorithms Hall of Fame — 40 Landmarks' },
  ];

  const ARTICLE_CATS = {
    all: 'All Articles',
    primers: 'Core Primers',
    leetcode: 'LeetCode Deep Dives',
    puzzles: 'Puzzles & Games',
    'cs-theory': 'CS Theory & Math',
    systems: 'Systems & Crypto',
    rust: 'Rust & Perf',
  };

  const SOURCE_LABELS = {
    questions: 'Interview Q&A',
    cards: 'LeetCode Flashcards',
    'embedded-questions': 'Embedded Q&A',
    'embedded-cards': 'Embedded Flashcards',
    'catalogue-questions': 'Catalogue Q&A',
    'catalogue-cards': 'Catalogue Flashcards',
  };

  const state = {
    meta: null,
    projects: [],
    projectsByCode: new Map(),
    articles: [],
    articlesById: new Map(),
    articleCategories: [],
    banks: [],
    references: [],
    projectFiles: new Map(),
    runStates: new Map(),
    solved: loadStore(LS.solved, {}),
    drafts: loadStore(LS.drafts, {}),
    study: loadStore(LS.study, {}),
    lastProject: loadStore(LS.last, null),
    view: 'projects',
    mounted: null,
    selectedCode: null,
    selectedArticleId: null,
    selectedBankId: null,
    filters: {
      projectQuery: '',
      projectTier: 'all',
      articleQuery: '',
      articleCategory: 'all',
      refQuery: '',
      refCategory: 'all',
    },
    revealedHints: new Map(),
    currentProjectMeta: null,
    editor: null,
    studySession: null,
    sidebarCollapsed: window.innerWidth <= 720,
    briefOpen: false,
    articleScrollCleanup: null,
    outputCollapsed: new Set(),
    draftSaveTimer: null,
    toastTimer: null,
  };

  if (!state.solved || typeof state.solved !== 'object' || Array.isArray(state.solved)) state.solved = {};
  if (!state.drafts || typeof state.drafts !== 'object' || Array.isArray(state.drafts)) state.drafts = {};
  if (!state.study || typeof state.study !== 'object' || Array.isArray(state.study)) state.study = {};

  // ------------------------------------------------------------------ stores
  function loadStore(key, fallback) {
    try {
      const raw = localStorage.getItem(key);
      return raw == null ? fallback : JSON.parse(raw);
    } catch (_err) {
      return fallback;
    }
  }

  function saveStore(key, value) {
    try {
      localStorage.setItem(key, JSON.stringify(value));
      return true;
    } catch (_err) {
      return false;
    }
  }

  function flushDrafts() {
    if (state.draftSaveTimer) {
      clearTimeout(state.draftSaveTimer);
      state.draftSaveTimer = null;
    }
    saveStore(LS.drafts, state.drafts);
  }

  // ----------------------------------------------------------------- helpers
  function esc(value) {
    return String(value == null ? '' : value).replace(/[&<>"']/g, (ch) => ({
      '&': '&amp;',
      '<': '&lt;',
      '>': '&gt;',
      '"': '&quot;',
      "'": '&#39;',
    }[ch]));
  }

  function formatMs(ms) {
    const n = Number(ms) || 0;
    return n >= 1000 ? `${(n / 1000).toFixed(n % 1000 === 0 ? 0 : 1)}s` : `${n} ms`;
  }

  function mdInline(text) {
    try {
      return DOMPurify.sanitize(marked.parseInline(String(text == null ? '' : text), { async: false }));
    } catch (_err) {
      return esc(text);
    }
  }

  function mdBlock(text) {
    try {
      return DOMPurify.sanitize(marked.parse(String(text == null ? '' : text), { async: false }));
    } catch (_err) {
      return `<pre>${esc(text)}</pre>`;
    }
  }

  function enhanceMarkdown(root) {
    if (!root) return;
    root.querySelectorAll('pre code').forEach((block) => {
      try {
        if (window.hljs) window.hljs.highlightElement(block);
      } catch (_err) {
        /* highlighting is best-effort */
      }
    });
    root.querySelectorAll('pre').forEach((pre) => {
      if (pre.parentElement && pre.parentElement.classList.contains('code-block')) return;
      const wrap = document.createElement('div');
      wrap.className = 'code-block';
      pre.parentNode.insertBefore(wrap, pre);
      wrap.appendChild(pre);
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'copy-code';
      btn.textContent = 'Copy';
      btn.title = 'Copy code';
      btn.setAttribute('aria-label', 'Copy code');
      btn.addEventListener('click', () => {
        const text = pre.textContent || '';
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(text).then(() => {
            btn.textContent = 'Copied';
            setTimeout(() => { if (btn.isConnected) btn.textContent = 'Copy'; }, 1400);
          }).catch(() => toast('Could not copy code', 'error'));
        } else {
          toast('Clipboard is unavailable in this browser', 'error');
        }
      });
      wrap.appendChild(btn);
    });
    root.querySelectorAll('a').forEach((a) => {
      const href = a.getAttribute('href') || '';
      if (/^https?:\/\//i.test(href)) {
        a.target = '_blank';
        a.rel = 'noopener noreferrer';
      }
    });
  }

  function linkifyRef(text) {
    const escaped = esc(text);
    return escaped.replace(/(https?:\/\/[^\s<]+)/g, (url) =>
      `<a href="${url}" target="_blank" rel="noopener noreferrer">${url}</a>`);
  }

  function resolveRefUrl(url) {
    if (/^(https?:|mailto:|#)/i.test(url)) return url;
    return REPO_BLOB_BASE + String(url).replace(/^\.\//, '').replace(/^\/+/, '');
  }

  function tierInfo(id) {
    return TIERS.find((t) => t.id === id) || { id, short: id, full: id };
  }

  function toast(message, kind) {
    const root = document.getElementById('toast-root');
    if (!root) return;
    const el = document.createElement('div');
    el.className = `toast ${kind || ''}`.trim();
    el.textContent = message;
    root.appendChild(el);
    setTimeout(() => {
      el.style.transition = 'opacity .2s, transform .2s';
      el.style.opacity = '0';
      el.style.transform = 'translateY(4px)';
      setTimeout(() => el.remove(), 220);
    }, 2600);
  }

  // ------------------------------------------------------------ WASM bridge
  let wasm = null;

  async function initWasm() {
    const url = 'rust_practice_web.wasm';
    const response = await fetch(url);
    if (!response.ok) throw new Error(`failed to fetch ${url}: HTTP ${response.status}`);
    let instance;
    try {
      instance = (await WebAssembly.instantiateStreaming(response.clone(), {})).instance;
    } catch (_streamErr) {
      const bytes = await response.arrayBuffer();
      instance = (await WebAssembly.instantiate(bytes, {})).instance;
    }
    wasm = instance.exports;
    if (!wasm || typeof wasm.api_call !== 'function') {
      throw new Error('WASM module is missing the api_call export');
    }
  }

  function wasmCall(request) {
    const encoder = new TextEncoder();
    const decoder = new TextDecoder();
    const input = encoder.encode(JSON.stringify(request));
    const inPtr = wasm.wasm_alloc(input.length);
    new Uint8Array(wasm.memory.buffer, inPtr, input.length).set(input);
    const outPtr = wasm.api_call(inPtr, input.length);
    const outLen = wasm.api_result_len();
    const output = new Uint8Array(wasm.memory.buffer, outPtr, outLen).slice();
    wasm.wasm_dealloc(inPtr, input.length);
    const parsed = JSON.parse(decoder.decode(output));
    if (parsed && parsed.error) throw new Error(parsed.error);
    return parsed;
  }

  function updateTopProgress() {
    const el = document.getElementById('solved-count');
    if (el) el.textContent = String(Object.keys(state.solved).length);
  }

  function updateCounts() {
    const np = document.getElementById('nav-projects-count');
    const na = document.getElementById('nav-primers-count');
    if (np) np.textContent = String(state.projects.length);
    if (na) na.textContent = String(state.articles.length);
    updateTopProgress();
  }

  // ----------------------------------------------------------------- router
  function parseRoute() {
    const raw = (location.hash || '').replace(/^#\/?/, '');
    return raw.split('/').filter(Boolean).map((part) => {
      try {
        return decodeURIComponent(part);
      } catch (_err) {
        return part;
      }
    });
  }

  function setActiveNav(view) {
    document.querySelectorAll('.mainnav a[data-nav]').forEach((a) => {
      const active = a.dataset.nav === view;
      a.classList.toggle('active', active);
      if (active) a.setAttribute('aria-current', 'page');
      else a.removeAttribute('aria-current');
    });
  }

  function handleRoute() {
    flushDrafts();
    state.briefOpen = false;
    if (state.articleScrollCleanup) {
      state.articleScrollCleanup();
      state.articleScrollCleanup = null;
    }
    closeMoreMenu();
    const parts = parseRoute();
    let view = parts[0] || 'projects';
    if (!['projects', 'primers', 'study', 'references'].includes(view)) view = 'projects';
    state.view = view;
    state.selectedCode = view === 'projects' ? (parts[1] || null) : null;
    state.selectedArticleId = view === 'primers' ? (parts[1] || null) : null;
    state.selectedBankId = view === 'study' ? (parts[1] || null) : null;
    setActiveNav(view);
    if (view === 'projects') showProjects();
    else if (view === 'primers') showPrimers();
    else if (view === 'study') showStudy();
    else showReferences();
  }

  // --------------------------------------------------------------- projects
  function buildProjectsShell() {
    document.getElementById('view-root').innerHTML = `
      <div class="projects-layout">
        <aside class="sidebar">
          <div class="sidebar-head">
            <div class="sidebar-title-row">
              <span class="sidebar-title">Projects</span>
              <span class="sidebar-sub" id="project-count-label">200</span>
            </div>
            <div class="search-wrap">
              <input id="project-search" class="input" type="search" placeholder="Search code, title, concepts…" autocomplete="off" spellcheck="false">
              <button class="search-clear" id="project-search-clear" type="button" title="Clear search" hidden>×</button>
            </div>
            <select id="tier-select" class="select" aria-label="Filter by tier"></select>
          </div>
          <div class="sidebar-list" id="project-list"></div>
        </aside>
        <section class="workspace" id="workspace"></section>
      </div>`;
    state.mounted = 'projects';

    const input = document.getElementById('project-search');
    const clear = document.getElementById('project-search-clear');
    input.value = state.filters.projectQuery;
    syncClearButton(input, clear);

    input.addEventListener('input', () => {
      state.filters.projectQuery = input.value;
      syncClearButton(input, clear);
      renderProjectList();
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        input.value = '';
        state.filters.projectQuery = '';
        syncClearButton(input, clear);
        renderProjectList();
      }
    });
    clear.addEventListener('click', () => {
      input.value = '';
      state.filters.projectQuery = '';
      syncClearButton(input, clear);
      input.focus();
      renderProjectList();
    });

    const tierSelect = document.getElementById('tier-select');
    tierSelect.addEventListener('change', () => {
      state.filters.projectTier = tierSelect.value;
      renderProjectList();
    });

    document.getElementById('project-list').addEventListener('click', (e) => {
      const btn = e.target.closest('.project-item');
      if (!btn) return;
      location.hash = `#/projects/${encodeURIComponent(btn.dataset.code)}`;
    });
    applySidebarState();
  }

  function syncClearButton(input, clear) {
    if (clear) clear.hidden = !input.value;
  }

  function tierCount(tierId) {
    if (tierId === 'all') return state.projects.length;
    return state.projects.filter((p) => p.tier === tierId).length;
  }

  function renderTierPills() {
    const el = document.getElementById('tier-select');
    if (!el) return;
    el.innerHTML = TIERS.map((t) =>
      `<option value="${esc(t.id)}">${esc(t.full)} · ${tierCount(t.id)}</option>`).join('');
    el.value = state.filters.projectTier;
  }

  function applySidebarState() {
    const layout = document.querySelector('.projects-layout');
    if (layout) layout.classList.toggle('sidebar-hidden', !!state.sidebarCollapsed);
    const btn = document.getElementById('btn-sidebar-toggle');
    if (btn) {
      btn.classList.toggle('active', state.sidebarCollapsed);
      btn.title = state.sidebarCollapsed ? 'Show project list' : 'Hide project list';
    }
  }

  function refreshEditor() {
    requestAnimationFrame(() => {
      if (state.editor) {
        try { state.editor.refresh(); } catch (_err) { /* noop */ }
      }
    });
  }

  function filteredProjects() {
    const q = state.filters.projectQuery.trim().toLowerCase();
    const tier = state.filters.projectTier;
    return state.projects.filter((p) => {
      if (tier !== 'all' && p.tier !== tier) return false;
      if (!q) return true;
      return [p.code, p.id, p.title, p.summary, p.concepts, p.stack, p.sub_tier || '']
        .some((field) => String(field).toLowerCase().includes(q));
    });
  }

  function projectItemHtml(p) {
    const solved = !!state.solved[p.code];
    const active = state.selectedCode === p.code;
    return `<button type="button" class="project-item ${active ? 'active' : ''} ${solved ? 'solved' : ''}" data-code="${esc(p.code)}">
      <span class="tier-dot t-${esc(p.tier)}"></span>
      <span class="item-code">${esc(p.code)}</span>
      <span class="item-title">${esc(p.title)}</span>
      <span class="item-check">${solved ? '✓' : ''}</span>
    </button>`;
  }

  function renderProjectList() {
    const listEl = document.getElementById('project-list');
    if (!listEl) return;
    const q = state.filters.projectQuery.trim();
    const tier = state.filters.projectTier;
    const matches = filteredProjects();
    const label = document.getElementById('project-count-label');
    if (label) {
      label.textContent = (q || tier !== 'all') ? `${matches.length} / ${state.projects.length}` : String(state.projects.length);
    }
    if (!matches.length) {
      listEl.innerHTML = `<div class="empty-state"><strong>No projects found</strong><span>Try a different search or tier.</span></div>`;
      return;
    }
    if (tier === 'all') {
      let html = '';
      for (const t of TIERS.slice(1)) {
        const group = matches.filter((p) => p.tier === t.id);
        if (!group.length) continue;
        html += `<div class="tier-group-head"><span class="tier-dot t-${esc(t.id)}"></span>${esc(t.short)}<span class="line"></span><span>${group.length}</span></div>`;
        html += group.map(projectItemHtml).join('');
      }
      listEl.innerHTML = html;
    } else {
      listEl.innerHTML = `<div class="list-meta">${matches.length} project${matches.length === 1 ? '' : 's'} · ${esc(tierInfo(tier).full)}</div>` + matches.map(projectItemHtml).join('');
    }
  }

  function updateActiveProjectItem() {
    document.querySelectorAll('.project-item').forEach((el) => {
      el.classList.toggle('active', el.dataset.code === state.selectedCode);
    });
  }

  function showProjects() {
    if (state.mounted !== 'projects') buildProjectsShell();
    renderTierPills();
    renderProjectList();
    if (state.selectedCode) openProject(state.selectedCode);
    else renderWelcome();
  }

  function openProject(code) {
    const ws = document.getElementById('workspace');
    if (!ws) return;
    const meta = state.projects.find((p) => p.code === code)
      || state.projects.find((p) => p.code.toLowerCase() === String(code).toLowerCase())
      || state.projects.find((p) => p.id.toLowerCase() === String(code).toLowerCase());
    if (!meta) {
      state.currentProjectMeta = null;
      state.selectedCode = null;
      ws.innerHTML = `<div class="empty-state"><strong>Project not found</strong><span>Unknown project “${esc(code)}”.</span><div style="margin-top:14px"><a class="btn" href="#/projects">Back to the catalogue</a></div></div>`;
      return;
    }
    state.selectedCode = meta.code;
    state.lastProject = meta.code;
    saveStore(LS.last, state.lastProject);
    let files = state.projectFiles.get(meta.code);
    if (!files) {
      try {
        const res = wasmCall({ action: 'project', code: meta.code });
        files = res.project;
      } catch (err) {
        files = { error: err.message };
      }
      state.projectFiles.set(meta.code, files);
    }
    if (files.error) {
      state.currentProjectMeta = null;
      ws.innerHTML = `<div class="empty-state"><strong>Could not load project files</strong><span>${esc(files.error)}</span></div>`;
      return;
    }
    updateActiveProjectItem();
    renderProjectWorkspace(meta, files);
  }

  function renderWelcome() {
    state.currentProjectMeta = null;
    const ws = document.getElementById('workspace');
    if (!ws) return;
    const total = state.projects.length;
    const last = state.lastProject ? state.projectsByCode.get(state.lastProject) : null;
    const tierButtons = TIERS.slice(1).map((t) =>
      `<button type="button" class="tier-card-btn" data-welcome-tier="${esc(t.id)}" title="${esc(t.full)}">
        <span class="tier-dot t-${esc(t.id)}"></span>
        <span class="tier-name">${esc(t.full)}</span>
        <span class="tier-n">${tierCount(t.id)}</span>
      </button>`).join('');

    ws.innerHTML = `
      <div class="welcome">
        <div class="welcome-inner">
          <h1>A quiet place<br>to <em>practice Rust.</em></h1>
          <p class="hero-sub">The <strong>rust_practice</strong> study room — 200 projects from first steps to grandmaster, primers for the ideas behind them, and flashcards for the gaps. Drafts and progress stay in this browser, no account needed.</p>
          <div class="hero-actions">
            ${last
              ? `<button type="button" class="btn btn-primary" id="btn-resume" title="${esc(last.title)}">Continue ${esc(last.code)}</button>`
              : `<button type="button" class="btn btn-primary" id="btn-start">Start with project 0.01</button>`}
            <button type="button" class="btn btn-quiet" id="btn-random">Pick one for me</button>
          </div>

          <section class="welcome-tiers" aria-labelledby="tiers-title">
            <div class="wt-head">
              <h2 id="tiers-title">Browse by tier</h2>
              <span>${total} projects · start at Tier 0</span>
            </div>
            <div class="tier-grid">${tierButtons}</div>
          </section>

          <p class="welcome-foot">
            <a href="${REPO_URL}" target="_blank" rel="noopener noreferrer">Source on GitHub ↗</a>
            <span class="dot-sep">·</span>
            <span>Tests run on <a href="https://play.rust-lang.org" target="_blank" rel="noopener noreferrer">play.rust-lang.org</a> only when you press Run tests.</span>
          </p>
        </div>
      </div>`;

    const bindClick = (id, fn) => {
      const el = document.getElementById(id);
      if (el) el.addEventListener('click', fn);
    };
    bindClick('btn-start', () => { location.hash = '#/projects/0.01'; });
    bindClick('btn-resume', () => { if (last) location.hash = `#/projects/${encodeURIComponent(last.code)}`; });
    bindClick('btn-random', () => {
      const pool = state.projects;
      const pick = pool[Math.floor(Math.random() * pool.length)];
      if (pick) location.hash = `#/projects/${encodeURIComponent(pick.code)}`;
    });
    ws.querySelectorAll('[data-welcome-tier]').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.filters.projectTier = btn.dataset.welcomeTier;
        renderTierPills();
        renderProjectList();
        if (state.sidebarCollapsed) {
          state.sidebarCollapsed = false;
          applySidebarState();
        }
        const list = document.getElementById('project-list');
        if (list) list.scrollTop = 0;
      });
    });
  }

  function renderProjectWorkspace(meta, files) {
    state.currentProjectMeta = meta;
    if (!state.revealedHints.has(meta.code)) state.revealedHints.set(meta.code, 0);
    const ws = document.getElementById('workspace');
    if (!ws) return;
    const solved = !!state.solved[meta.code];
    const t = tierInfo(meta.tier);
    const exercises = meta.exercises || [];
    const references = meta.references || [];
    const hints = meta.hints || [];
    const projectIndex = state.projects.findIndex((p) => p.code === meta.code);
    const prevProject = projectIndex > 0 ? state.projects[projectIndex - 1] : null;
    const nextProject = projectIndex >= 0 && projectIndex < state.projects.length - 1
      ? state.projects[projectIndex + 1] : null;

    ws.innerHTML = `
      <div class="project-header">
        <div class="ph-main">
          <button type="button" class="btn btn-ghost btn-sm sidebar-toggle" id="btn-sidebar-toggle" title="Hide project list">☰</button>
          <span class="code-chip">${esc(meta.code)}</span>
          <div class="ph-title-wrap">
            <h1>${esc(meta.title)}</h1>
            <div class="ph-meta">
              <span title="${esc(t.full)}">${esc(t.short)}</span>
              <span class="meta-sep">·</span>
              <span>${meta.test_count} tests</span>
              <span class="meta-sep">·</span>
              <span>${formatMs(meta.time_limit_ms)} budget</span>
              <span class="meta-sep">·</span>
              <span class="solved-tag ${solved ? 'solved' : ''}" data-solved-badge>${solved ? '✓ Solved' : 'Not solved'}</span>
            </div>
          </div>
        </div>
        <div class="ph-actions">
          <button type="button" class="btn btn-sm" id="btn-brief" title="Problem statement, concepts, exercises, and hints">Brief &amp; hints</button>
          <div class="menu-wrap">
            <button type="button" class="btn btn-sm btn-icon" id="btn-more" title="More actions" aria-haspopup="menu" aria-expanded="false">⋯</button>
            <div class="menu" id="more-menu" hidden>
              <button type="button" class="menu-item" id="menu-reset">Reset to template</button>
              <button type="button" class="menu-item" id="menu-solution">Load reference solution</button>
              <button type="button" class="menu-item" id="menu-copy">Copy code</button>
            </div>
          </div>
          <button type="button" class="btn btn-primary btn-sm" id="btn-run">Run tests</button>
        </div>
      </div>
      <div class="editor-stage">
        <div class="editor-wrap"><div id="editor"></div></div>
        <div class="editor-statusbar">
          <span id="save-state">Saved locally</span>
          <span class="statusbar-hint"><kbd>Ctrl</kbd>/<kbd>⌘</kbd>+<kbd>Enter</kbd> run tests</span>
        </div>
        <div class="output-panel" id="output-panel" hidden></div>
      </div>
      <div class="drawer-backdrop" id="brief-backdrop"></div>
      <aside class="brief-drawer" id="brief-drawer" aria-hidden="true" aria-label="Project brief and hints">
        <div class="drawer-head">
          <div>
            <div class="drawer-kicker">${esc(meta.code)} · ${esc(t.full)}</div>
            <div class="drawer-title">${esc(meta.title)}</div>
          </div>
          <button type="button" class="btn btn-ghost btn-sm" id="btn-brief-close" title="Close problem brief">✕</button>
        </div>
        <div class="drawer-body">
          <p class="brief-summary">${esc(meta.summary)}</p>
          <details class="brief-acc" open>
            <summary>Approach &amp; concepts</summary>
            <div class="acc-body">
              <div class="brief-section">
                <h4>Concepts</h4>
                <div class="inline-md">${mdInline(meta.concepts)}</div>
              </div>
              <div class="brief-section">
                <h4>Architecture blueprint</h4>
                <div class="inline-md">${mdInline(meta.architecture)}</div>
              </div>
            </div>
          </details>
          <details class="brief-acc">
            <summary>Exercises <span class="acc-count">${exercises.length}</span></summary>
            <div class="acc-body">
              ${exercises.length
                ? `<ol class="exercise-list">${exercises.map((ex) => `<li><span class="inline-md">${mdInline(ex)}</span></li>`).join('')}</ol>`
                : '<div class="empty-acc">No exercises listed.</div>'}
            </div>
          </details>
          <details class="brief-acc">
            <summary>Hints <span class="acc-count">${hints.length}</span></summary>
            <div class="acc-body">
              <div class="hints-box" id="hints-box"></div>
            </div>
          </details>
          <details class="brief-acc">
            <summary>References <span class="acc-count">${references.length}</span></summary>
            <div class="acc-body">
              ${references.length
                ? `<ul class="ref-list">${references.map((r) => `<li>${linkifyRef(r)}</li>`).join('')}</ul>`
                : '<div class="empty-acc">No references listed.</div>'}
            </div>
          </details>
          <details class="brief-acc">
            <summary>Stack &amp; details</summary>
            <div class="acc-body">
              <div class="brief-section">
                <h4>Stack</h4>
                <div class="inline-md">${mdInline(meta.stack)}</div>
              </div>
              <div class="brief-section">
                <h4>${esc(meta.stretch_label || 'Stretch')}</h4>
                <div class="inline-md">${mdInline(meta.stretch)}</div>
              </div>
              <div class="brief-section">
                <h4>Submission path</h4>
                <div class="mono" style="font-size:11px;color:var(--muted);overflow-wrap:anywhere">submissions/catalogue/${esc(meta.submission)}</div>
              </div>
              ${meta.sub_tier ? `<div class="brief-section"><h4>Sub-tier</h4><div class="inline-md">${esc(meta.sub_tier)}</div></div>` : ''}
            </div>
          </details>
        </div>
        <div class="drawer-foot">
          ${prevProject
            ? `<a class="drawer-prev" href="#/projects/${encodeURIComponent(prevProject.code)}"><span class="drawer-nav-label">← Previous</span><span class="drawer-nav-title">${esc(prevProject.code)} · ${esc(prevProject.title)}</span></a>`
            : '<span></span>'}
          ${nextProject
            ? `<a class="drawer-next" href="#/projects/${encodeURIComponent(nextProject.code)}"><span class="drawer-nav-label">Next →</span><span class="drawer-nav-title">${esc(nextProject.code)} · ${esc(nextProject.title)}</span></a>`
            : ''}
        </div>
      </aside>`;

    renderHints(meta);
    initEditor(meta, files);
    applySidebarState();
    setBriefOpen(false);
    renderOutput(meta.code);
    updateRunButton(meta.code);

    document.getElementById('btn-sidebar-toggle').addEventListener('click', () => {
      state.sidebarCollapsed = !state.sidebarCollapsed;
      applySidebarState();
      refreshEditor();
    });
    document.getElementById('btn-brief').addEventListener('click', () => setBriefOpen(!state.briefOpen));
    document.getElementById('btn-brief-close').addEventListener('click', () => setBriefOpen(false));
    document.getElementById('brief-backdrop').addEventListener('click', () => setBriefOpen(false));

    const moreBtn = document.getElementById('btn-more');
    const moreMenu = document.getElementById('more-menu');
    moreBtn.addEventListener('click', (e) => {
      e.stopPropagation();
      const willOpen = moreMenu.hidden;
      closeMoreMenu();
      moreMenu.hidden = !willOpen;
      moreBtn.setAttribute('aria-expanded', String(willOpen));
    });
    moreMenu.addEventListener('click', (e) => e.stopPropagation());

    const bindMenuAction = (id, fn) => {
      const el = document.getElementById(id);
      if (el) el.addEventListener('click', () => {
        closeMoreMenu();
        fn();
      });
    };

    bindMenuAction('menu-reset', () => {
      const cm = state.editor;
      if (!cm) return;
      if (cm.getValue() !== files.template && !confirm('Reset the editor to the starter template? Your current draft for this project will be replaced.')) return;
      cm.setValue(files.template);
      state.drafts[meta.code] = files.template;
      saveStore(LS.drafts, state.drafts);
      setSaveState('Template restored');
      refreshEditor();
      toast('Editor reset to starter template', 'success');
    });
    bindMenuAction('menu-solution', () => {
      const cm = state.editor;
      if (!cm) return;
      const current = cm.getValue();
      if (current !== files.template && current !== files.solution && !confirm('Load the reference solution into the editor? This replaces your current draft.')) return;
      cm.setValue(files.solution);
      state.drafts[meta.code] = files.solution;
      saveStore(LS.drafts, state.drafts);
      setSaveState('Reference solution loaded');
      refreshEditor();
      toast('Reference solution loaded', 'success');
    });
    bindMenuAction('menu-copy', () => {
      const cm = state.editor;
      if (!cm) return;
      const text = cm.getValue();
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).then(() => toast('Code copied to clipboard', 'success')).catch(() => toast('Could not copy code', 'error'));
      } else {
        toast('Clipboard is unavailable in this browser', 'error');
      }
    });
    document.getElementById('btn-run').addEventListener('click', runCurrentTests);
  }

  function closeMoreMenu() {
    const menu = document.getElementById('more-menu');
    if (menu) menu.hidden = true;
    const btn = document.getElementById('btn-more');
    if (btn) btn.setAttribute('aria-expanded', 'false');
  }

  function setBriefOpen(open) {
    state.briefOpen = !!open;
    const drawer = document.getElementById('brief-drawer');
    const backdrop = document.getElementById('brief-backdrop');
    const btn = document.getElementById('btn-brief');
    if (drawer) {
      drawer.classList.toggle('open', state.briefOpen);
      drawer.setAttribute('aria-hidden', String(!state.briefOpen));
    }
    if (backdrop) backdrop.classList.toggle('open', state.briefOpen);
    if (btn) btn.classList.toggle('active', state.briefOpen);
  }

  function setSaveState(text) {
    const el = document.getElementById('save-state');
    if (el) el.textContent = text;
  }

  function initEditor(meta, files) {
    const container = document.getElementById('editor');
    if (!container) return;
    const hasDraft = Object.prototype.hasOwnProperty.call(state.drafts, meta.code);
    const initial = hasDraft ? state.drafts[meta.code] : files.template;
    state.editor = CodeMirror(container, {
      value: initial,
      mode: 'rust',
      theme: 'paper',
      lineNumbers: true,
      tabSize: 4,
      indentUnit: 4,
      indentWithTabs: false,
      matchBrackets: true,
      autoCloseBrackets: true,
      styleActiveLine: true,
      lineWrapping: false,
      viewportMargin: 20,
      scrollbarStyle: 'native',
      extraKeys: {
        Tab: (cm) => {
          if (cm.somethingSelected()) cm.indentMore();
          else cm.replaceSelection('    ', 'end');
        },
        'Shift-Tab': 'indentLess',
        'Ctrl-Enter': () => runCurrentTests(),
        'Cmd-Enter': () => runCurrentTests(),
      },
    });
    const cm = state.editor;
    setSaveState(hasDraft && initial !== files.template ? 'Draft restored' : 'Saved locally');
    refreshEditor();

    cm.on('change', () => {
      const code = state.currentProjectMeta && state.currentProjectMeta.code;
      if (!code || state.editor !== cm) return;
      state.drafts[code] = cm.getValue();
      setSaveState('Saving…');
      if (state.draftSaveTimer) clearTimeout(state.draftSaveTimer);
      state.draftSaveTimer = setTimeout(() => {
        state.draftSaveTimer = null;
        const ok = saveStore(LS.drafts, state.drafts);
        if (state.currentProjectMeta && state.currentProjectMeta.code === code) {
          setSaveState(ok ? 'Saved locally' : 'Draft storage full');
        }
      }, 250);
    });
  }

  function renderHints(meta) {
    const box = document.getElementById('hints-box');
    if (!box) return;
    const hints = meta.hints || [];
    const total = hints.length;
    const count = Math.max(0, Math.min(state.revealedHints.get(meta.code) || 0, total));
    let html = '';
    for (let i = 0; i < count; i += 1) {
      html += `<div class="hint-card"><span class="hint-label">Hint ${i + 1} of ${total}</span><span class="inline-md">${mdInline(hints[i])}</span></div>`;
    }
    if (count < total) {
      html += `<div class="hint-actions"><button type="button" class="btn btn-sm outline-accent" id="btn-next-hint">Reveal hint ${count + 1} of ${total}</button><span class="faint" style="font-size:11px">Try it before peeking</span></div>`;
    } else if (total > 0) {
      html += `<div class="hint-actions"><span class="faint" style="font-size:11px">All hints revealed.</span><button type="button" class="btn btn-ghost btn-sm" id="btn-hide-hints">Hide hints</button></div>`;
    }
    box.innerHTML = html || '<p class="faint">No hints for this project.</p>';
    const next = document.getElementById('btn-next-hint');
    if (next) next.addEventListener('click', () => {
      state.revealedHints.set(meta.code, count + 1);
      renderHints(meta);
    });
    const hide = document.getElementById('btn-hide-hints');
    if (hide) hide.addEventListener('click', () => {
      state.revealedHints.set(meta.code, 0);
      renderHints(meta);
    });
  }

  // ------------------------------------------------------- run tests / output
  function updateRunButton(code) {
    if (!state.currentProjectMeta || state.currentProjectMeta.code !== code) return;
    const btn = document.getElementById('btn-run');
    if (!btn) return;
    const running = !!(state.runStates.get(code) && state.runStates.get(code).status === 'running');
    btn.disabled = running;
    btn.innerHTML = running ? '<span class="run-spinner"></span> Running…' : 'Run tests';
  }

  async function runCurrentTests() {
    const meta = state.currentProjectMeta;
    const cm = state.editor;
    if (!meta || !cm) return;
    const code = meta.code;
    const existing = state.runStates.get(code);
    if (existing && existing.status === 'running') return;
    const source = cm.getValue();
    state.outputCollapsed.delete(code);
    state.runStates.set(code, { status: 'running', testCount: meta.test_count });
    updateRunButton(code);
    renderOutput(code);

    try {
      const harness = wasmCall({ action: 'harness', code, source });
      const started = performance.now();
      const response = await fetch(PLAYGROUND_URL, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          channel: 'stable',
          mode: 'release',
          edition: harness.edition || '2021',
          crateType: 'bin',
          tests: true,
          backtrace: false,
          code: harness.source,
        }),
      });
      const elapsedMs = Math.round(performance.now() - started);
      if (!response.ok) {
        const text = await response.text().catch(() => '');
        throw new Error(`Rust Playground returned HTTP ${response.status}${text ? `: ${text.slice(0, 240)}` : ''}`);
      }
      const data = await response.json();
      const result = interpretPlayground(data, harness.test_count, elapsedMs);
      state.runStates.set(code, result);
      if (result.status === 'passed') markSolved(code);
    } catch (err) {
      state.runStates.set(code, {
        status: 'error',
        message: String(err && err.message ? err.message : err),
        testCount: meta.test_count,
      });
    }
    updateRunButton(code);
    if (state.currentProjectMeta && state.currentProjectMeta.code === code) renderOutput(code);
  }

  function interpretPlayground(data, testCount, elapsedMs) {
    const stdout = String(data && data.stdout ? data.stdout : '');
    const stderr = String(data && data.stderr ? data.stderr : '');
    const tests = [];
    stdout.split(/\r?\n/).forEach((line) => {
      const m = line.match(/^test (.+?) \.\.\. (ok|FAILED|ignored)\b/);
      if (m) {
        tests.push({
          name: m[1].replace(/^__catalogue_grader_tests::/, ''),
          status: m[2],
        });
      }
    });
    let passed = tests.filter((t) => t.status === 'ok').length;
    let failed = tests.filter((t) => t.status === 'FAILED').length;
    let ignored = tests.filter((t) => t.status === 'ignored').length;
    const summary = stdout.match(/test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored/);
    const summaryFound = !!summary;
    if (summary) {
      passed = Number(summary[2]);
      failed = Number(summary[3]);
      ignored = Number(summary[4]);
    }
    let status;
    if (data && data.success === true && failed === 0 && passed > 0) status = 'passed';
    else if (tests.length > 0 || summaryFound) status = 'failed';
    else status = 'compile_error';
    return {
      status,
      passed,
      failed,
      ignored,
      tests,
      stdout,
      stderr,
      message: data && data.exitDetail ? String(data.exitDetail) : '',
      elapsedMs,
      testCount,
    };
  }

  function markSolved(code) {
    let changed = false;
    if (!state.solved[code]) {
      state.solved[code] = new Date().toISOString();
      changed = true;
      saveStore(LS.solved, state.solved);
    }
    updateTopProgress();
    if (changed) {
      document.querySelectorAll('.project-item').forEach((el) => {
        if (el.dataset.code === code) {
          el.classList.add('solved');
          const check = el.querySelector('.item-check');
          if (check) check.textContent = '✓';
        }
      });
    }
    if (state.currentProjectMeta && state.currentProjectMeta.code === code) {
      const badge = document.querySelector('[data-solved-badge]');
      if (badge) {
        badge.className = 'solved-tag solved';
        badge.textContent = '✓ Solved';
      }
    }
  }

  function renderOutput(code) {
    const panel = document.getElementById('output-panel');
    if (!panel) return;
    const run = state.runStates.get(code);
    if (!run) {
      panel.hidden = true;
      panel.innerHTML = '';
      panel.classList.remove('collapsed');
      refreshEditor();
      return;
    }

    panel.hidden = false;
    const collapsed = state.outputCollapsed.has(code) && run.status !== 'running';
    panel.classList.toggle('collapsed', collapsed);
    const headStart = `<div class="output-head"><span class="output-head-title">Tests</span>`;
    const controls = run.status === 'running'
      ? ''
      : `<div class="output-actions"><button type="button" class="btn btn-ghost btn-sm" id="btn-toggle-output" title="${collapsed ? 'Show test output' : 'Hide test output'}">${collapsed ? 'Show' : 'Hide'}</button>${collapsed ? '' : '<button type="button" class="btn btn-ghost btn-sm" id="btn-clear-output">Clear</button>'}</div>`;

    if (run.status === 'running') {
      panel.innerHTML = `${headStart}<span class="status-pill running"><span class="run-spinner"></span> running</span><span class="output-meta">compiling on Rust Playground…</span>${controls}</div>
        <div class="output-body"><div class="output-hint">Compiling your solution + hidden tests in <strong>release</strong> mode. This usually takes 2–4 seconds.</div></div>`;
      bindOutputActions(code);
      refreshEditor();
      return;
    }

    if (run.status === 'error') {
      panel.innerHTML = `${headStart}<span class="status-pill error">request failed</span>${controls}</div>
        <div class="output-body">
          <div class="output-hint">Could not run tests. Check your network connection or try again.</div>
          <pre class="output-pre stderr">${esc(run.message || 'Unknown error')}</pre>
        </div>`;
      bindOutputActions(code);
      refreshEditor();
      return;
    }

    if (run.status === 'compile_error') {
      const text = [run.stderr, run.stdout].filter(Boolean).join('\n').trim() || run.message || 'Compilation failed without diagnostics.';
      panel.innerHTML = `${headStart}<span class="status-pill compile_error">compile error</span><span class="output-meta">${esc(formatMs(run.elapsedMs || 0))}</span>${controls}</div>
        <div class="output-body">
          <div class="output-hint">The combined harness did not compile. Check the signatures and type errors below — and make sure your code matches the starter template.</div>
          <pre class="output-pre stderr">${esc(text)}</pre>
        </div>`;
      bindOutputActions(code);
      refreshEditor();
      return;
    }

    const passed = run.passed || 0;
    const failed = run.failed || 0;
    const total = passed + failed + (run.ignored || 0);
    const isPassed = run.status === 'passed';
    const pill = isPassed
      ? `<span class="status-pill passed">✓ all tests passed</span>`
      : `<span class="status-pill failed">✕ ${failed} failed · ${passed} passed</span>`;
    const metaText = `${passed}/${total || run.testCount} tests · ${esc(formatMs(run.elapsedMs || 0))}`;
    const testRows = (run.tests || []).length
      ? `<div class="test-list">${run.tests.map((t) => {
          const cls = t.status === 'ok' ? 'ok' : t.status === 'FAILED' ? 'failed' : 'ignored';
          const icon = t.status === 'ok' ? '✓' : t.status === 'FAILED' ? '✕' : '•';
          return `<div class="test-row ${cls}"><span class="t-icon">${icon}</span><span class="t-name">${esc(t.name)}</span></div>`;
        }).join('')}</div>`
      : '';
    const failStdout = !isPassed && run.stdout ? `<pre class="output-pre">${esc(run.stdout.trim())}</pre>` : '';
    const rawOut = [run.stderr, run.stdout].filter(Boolean).join('\n').trim();
    const rawDetails = rawOut
      ? `<details class="raw-details" ${isPassed ? '' : 'open'}><summary>${isPassed ? 'Show compiler output' : 'Show raw output'}</summary><pre class="output-pre">${esc(rawOut)}</pre></details>`
      : '';
    const projectIndex = state.projects.findIndex((p) => p.code === code);
    const nextAfter = projectIndex >= 0 ? state.projects[projectIndex + 1] : null;
    const nextLink = nextAfter
      ? ` <a class="inline-link" href="#/projects/${encodeURIComponent(nextAfter.code)}">Next: ${esc(nextAfter.code)} ${esc(nextAfter.title)} →</a>`
      : '';
    const successNote = isPassed
      ? `<div class="output-hint">Nice — all hidden tests passed. This project is marked <strong>solved</strong> in your browser.${nextLink}</div>`
      : `<div class="output-hint">Some tests failed. Read the assertion output below, open <strong>Brief &amp; hints</strong> for a nudge, and run again.</div>`;
    panel.innerHTML = `${headStart}${pill}<span class="output-meta">${metaText}</span>${controls}</div>
      <div class="output-body">
        ${successNote}
        ${testRows}
        ${failed ? failStdout : ''}
        ${rawDetails}
      </div>`;
    bindOutputActions(code);
    refreshEditor();
  }

  function bindOutputActions(code) {
    const toggle = document.getElementById('btn-toggle-output');
    if (toggle) toggle.addEventListener('click', () => {
      if (state.outputCollapsed.has(code)) state.outputCollapsed.delete(code);
      else state.outputCollapsed.add(code);
      renderOutput(code);
    });
    const clear = document.getElementById('btn-clear-output');
    if (clear) clear.addEventListener('click', () => {
      state.runStates.delete(code);
      state.outputCollapsed.delete(code);
      renderOutput(code);
    });
  }

  // ---------------------------------------------------------------- primers
  function buildPrimersShell() {
    document.getElementById('view-root').innerHTML = `
      <div class="primers-layout">
        <aside class="sidebar">
          <div class="sidebar-head">
            <div class="sidebar-title-row">
              <span class="sidebar-title">Primer Library</span>
              <span class="sidebar-sub" id="article-count-label">18 articles</span>
            </div>
            <div class="search-wrap">
              <input id="article-search" class="input" type="search" placeholder="Search primers & deep dives…" autocomplete="off" spellcheck="false">
              <button class="search-clear" id="article-search-clear" type="button" title="Clear search" hidden>×</button>
            </div>
            <select id="article-cat-select" class="select" aria-label="Filter articles by category"></select>
          </div>
          <div class="sidebar-list" id="article-list"></div>
        </aside>
        <section class="reader" id="reader"></section>
      </div>`;
    state.mounted = 'primers';

    const input = document.getElementById('article-search');
    const clear = document.getElementById('article-search-clear');
    input.value = state.filters.articleQuery;
    syncClearButton(input, clear);
    const refresh = () => {
      renderArticleCats();
      renderArticleList();
      if (!state.selectedArticleId) renderActiveArticle();
    };
    input.addEventListener('input', () => {
      state.filters.articleQuery = input.value;
      syncClearButton(input, clear);
      refresh();
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        input.value = '';
        state.filters.articleQuery = '';
        syncClearButton(input, clear);
        refresh();
      }
    });
    clear.addEventListener('click', () => {
      input.value = '';
      state.filters.articleQuery = '';
      syncClearButton(input, clear);
      input.focus();
      refresh();
    });
    const catSelect = document.getElementById('article-cat-select');
    catSelect.addEventListener('change', () => {
      state.filters.articleCategory = catSelect.value;
      const matches = filteredArticles();
      if (matches.length) {
        const stillVisible = matches.some((a) => a.id === state.selectedArticleId);
        if (!stillVisible) {
          state.selectedArticleId = matches[0].id;
          history.replaceState(null, '', `#/primers/${encodeURIComponent(matches[0].id)}`);
        }
      }
      renderArticleList();
      renderActiveArticle();
    });
    document.getElementById('article-list').addEventListener('click', (e) => {
      const btn = e.target.closest('.article-item');
      if (!btn) return;
      location.hash = `#/primers/${encodeURIComponent(btn.dataset.id)}`;
    });
  }

  function filteredArticles() {
    const q = state.filters.articleQuery.trim().toLowerCase();
    const cat = state.filters.articleCategory;
    return state.articles.filter((a) => {
      if (cat !== 'all' && a.category !== cat) return false;
      if (!q) return true;
      return [a.title, a.subtitle, a.category, (a.tags || []).join(' '), a.content]
        .some((field) => String(field).toLowerCase().includes(q));
    });
  }

  function renderArticleCats() {
    const el = document.getElementById('article-cat-select');
    if (!el) return;
    const cats = state.articleCategories && state.articleCategories.length ? state.articleCategories : ['all', 'primers', 'leetcode', 'puzzles', 'cs-theory', 'systems', 'rust'];
    el.innerHTML = cats.map((cat) => {
      const count = cat === 'all' ? state.articles.length : state.articles.filter((a) => a.category === cat).length;
      return `<option value="${esc(cat)}">${esc(ARTICLE_CATS[cat] || cat)} · ${count}</option>`;
    }).join('');
    el.value = state.filters.articleCategory;
  }

  function activeArticle() {
    if (state.selectedArticleId && state.articlesById.has(state.selectedArticleId)) return state.articlesById.get(state.selectedArticleId);
    const matches = filteredArticles();
    return matches[0] || null;
  }

  function renderArticleList() {
    const el = document.getElementById('article-list');
    if (!el) return;
    const matches = filteredArticles();
    const label = document.getElementById('article-count-label');
    if (label) label.textContent = (`${matches.length} of ${state.articles.length}`).replace(' of ', ' / ');
    if (!matches.length) {
      el.innerHTML = `<div class="empty-state"><strong>No articles found</strong><span>Try a different search or category.</span></div>`;
      return;
    }
    const active = activeArticle();
    el.innerHTML = matches.map((a) => {
      const isActive = active && active.id === a.id;
      return `<button type="button" class="article-item ${isActive ? 'active' : ''}" data-id="${esc(a.id)}">
        <span class="a-top"><span class="a-cat">${esc(ARTICLE_CATS[a.category] || a.category)}</span><span>·</span><span>${a.est_minutes} min</span></span>
        <span class="a-title">${esc(a.title)}</span>
      </button>`;
    }).join('');
  }

  function renderActiveArticle() {
    const reader = document.getElementById('reader');
    if (!reader) return;
    const article = activeArticle();
    if (!article) {
      reader.innerHTML = `<div class="empty-state"><strong>No article selected</strong><span>Try clearing the search or choosing another category.</span></div>`;
      return;
    }
    renderArticle(article);
  }

  function slugifyHeading(text, index) {
    const base = String(text || '')
      .toLowerCase()
      .replace(/[^a-z0-9\s-]/g, '')
      .trim()
      .replace(/\s+/g, '-')
      .replace(/-+/g, '-')
      .slice(0, 48)
      .replace(/^-|-$/g, '');
    return `${base || 'section'}-${index}`;
  }

  function buildArticleToc(body) {
    const headings = Array.from(body.querySelectorAll('h2, h3'));
    if (headings.length < 2) return { list: '', headings: [] };
    const items = headings.map((heading, index) => {
      const id = slugifyHeading(heading.textContent, index);
      heading.id = id;
      return {
        id,
        level: heading.tagName === 'H3' ? 3 : 2,
        text: heading.textContent.trim(),
      };
    });
    const list = items.map((item) =>
      `<button type="button" class="toc-link toc-l${item.level}" data-target="${esc(item.id)}">${esc(item.text)}</button>`).join('');
    return { list, headings: items };
  }

  function attachArticleScrollSpy(reader, body, headings) {
    if (state.articleScrollCleanup) {
      state.articleScrollCleanup();
      state.articleScrollCleanup = null;
    }
    if (!headings.length) return;
    const links = Array.from(reader.querySelectorAll('.toc-link'));
    const elements = headings.map((h) => document.getElementById(h.id)).filter(Boolean);
    if (!elements.length) return;
    const sync = () => {
      const containerScrolls = reader.scrollHeight > reader.clientHeight + 4;
      const threshold = (containerScrolls ? reader.getBoundingClientRect().top : 0) + 140;
      let activeId = elements[0].id;
      for (const el of elements) {
        if (el.getBoundingClientRect().top <= threshold) activeId = el.id;
        else break;
      }
      const atBottom = containerScrolls
        ? reader.scrollTop + reader.clientHeight >= reader.scrollHeight - 12
        : window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 12;
      if (atBottom) {
        activeId = elements[elements.length - 1].id;
      }
      links.forEach((link) => link.classList.toggle('active', link.dataset.target === activeId));
    };
    const handler = () => sync();
    reader.addEventListener('scroll', handler, { passive: true });
    window.addEventListener('scroll', handler, { passive: true });
    state.articleScrollCleanup = () => {
      reader.removeEventListener('scroll', handler);
      window.removeEventListener('scroll', handler);
    };
    const reduceMotion = !!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);
    links.forEach((link) => {
      link.addEventListener('click', () => {
        const target = document.getElementById(link.dataset.target);
        if (!target) return;
        const details = link.closest('details');
        const scrollToTarget = () => target.scrollIntoView({ behavior: reduceMotion ? 'auto' : 'smooth', block: 'start' });
        if (details && details.open) {
          details.open = false;
          requestAnimationFrame(scrollToTarget);
        } else {
          scrollToTarget();
        }
      });
    });
    sync();
  }

  function renderArticle(article) {
    const reader = document.getElementById('reader');
    if (!reader) return;
    const catLabel = ARTICLE_CATS[article.category] || article.category;
    const articleIndex = state.articles.findIndex((a) => a.id === article.id);
    const prev = articleIndex > 0 ? state.articles[articleIndex - 1] : null;
    const next = articleIndex >= 0 && articleIndex < state.articles.length - 1
      ? state.articles[articleIndex + 1] : null;
    reader.innerHTML = `
      <div class="reader-inner">
        <div class="reader-head">
          <div class="r-kicker">
            <span class="badge violet">${esc(catLabel)}</span>
            <span>${article.est_minutes} min read</span>
            <span>·</span>
            <span>${article.line_count} lines</span>
          </div>
          <h1>${esc(article.title)}</h1>
          <p class="r-sub">${esc(article.subtitle)}</p>
          <div class="tag-row">${(article.tags || []).map((tag) => `<span class="tag">${esc(tag)}</span>`).join('')}</div>
        </div>
        <div id="reader-toc-inline"></div>
        <div class="reader-grid" id="reader-grid">
          <article class="md-body" id="article-body"></article>
          <aside class="article-toc" id="reader-toc-aside" aria-label="On this page"></aside>
        </div>
        <nav class="reader-pager" aria-label="More primers">
          ${prev
            ? `<a class="pager-link prev" href="#/primers/${encodeURIComponent(prev.id)}"><span class="pager-label">← Previous</span><span class="pager-title">${esc(prev.title)}</span></a>`
            : '<span class="pager-spacer"></span>'}
          ${next
            ? `<a class="pager-link next" href="#/primers/${encodeURIComponent(next.id)}"><span class="pager-label">Next →</span><span class="pager-title">${esc(next.title)}</span></a>`
            : ''}
        </nav>
      </div>`;
    const body = document.getElementById('article-body');
    if (body) {
      body.innerHTML = mdBlock(article.content);
      enhanceMarkdown(body);
      const toc = buildArticleToc(body);
      const inlineHost = document.getElementById('reader-toc-inline');
      const asideHost = document.getElementById('reader-toc-aside');
      if (toc.headings.length) {
        if (inlineHost) {
          inlineHost.innerHTML = `<details class="toc-inline">
            <summary>On this page <span>${toc.headings.length} sections</span></summary>
            <nav class="toc-list">${toc.list}</nav>
          </details>`;
        }
        if (asideHost) {
          asideHost.innerHTML = `<div class="toc-title">On this page</div><nav class="toc-list">${toc.list}</nav>`;
        }
        attachArticleScrollSpy(reader, body, toc.headings);
      } else {
        if (inlineHost) inlineHost.hidden = true;
        if (asideHost) asideHost.hidden = true;
        const grid = document.getElementById('reader-grid');
        if (grid) grid.classList.add('no-toc');
        if (state.articleScrollCleanup) {
          state.articleScrollCleanup();
          state.articleScrollCleanup = null;
        }
      }
    }
    reader.scrollTop = 0;
  }

  function showPrimers() {
    if (state.mounted !== 'primers') buildPrimersShell();
    renderArticleCats();
    renderArticleList();
    renderActiveArticle();
  }

  // ------------------------------------------------------------------ study
  function buildStudyShell() {
    document.getElementById('view-root').innerHTML = `
      <div class="study-layout">
        <aside class="sidebar">
          <div class="sidebar-head">
            <div class="sidebar-title-row">
              <span class="sidebar-title">Study Decks</span>
              <span class="sidebar-sub">Active recall</span>
            </div>
            <div class="faint" style="font-size:11.5px">Think first, then reveal and rate — saved locally.</div>
          </div>
          <div class="sidebar-list">
            <div id="bank-list"></div>
            <div id="study-stats"></div>
          </div>
        </aside>
        <section class="study-main" id="study-main"></section>
      </div>`;
    state.mounted = 'study';
    document.getElementById('bank-list').addEventListener('click', (e) => {
      const btn = e.target.closest('[data-bank]');
      if (!btn) return;
      const id = btn.dataset.bank;
      if (parseRoute()[1] === id) {
        if (state.selectedBankId !== id) selectStudyBank(id);
      } else {
        location.hash = `#/study/${encodeURIComponent(id)}`;
      }
    });
  }

  function shuffle(items) {
    for (let i = items.length - 1; i > 0; i -= 1) {
      const j = Math.floor(Math.random() * (i + 1));
      [items[i], items[j]] = [items[j], items[i]];
    }
    return items;
  }

  function currentBank() {
    return state.banks.find((b) => b.id === state.selectedBankId) || state.banks[0] || null;
  }

  function startStudySession(bankId) {
    const bank = state.banks.find((b) => b.id === bankId);
    if (!bank) return;
    state.studySession = {
      bankId,
      queue: shuffle(bank.cards.map((_card, index) => index)),
      pos: 0,
      revealed: false,
      reviewed: 0,
      counts: { again: 0, hard: 0, good: 0, easy: 0 },
    };
  }

  function selectStudyBank(bankId) {
    state.selectedBankId = bankId;
    startStudySession(bankId);
    renderBankList();
    renderStudyStats();
    renderStudyMain();
  }

  function renderBankList() {
    const el = document.getElementById('bank-list');
    if (!el) return;
    el.innerHTML = state.banks.map((bank) => {
      const ratings = state.study[bank.id] || {};
      const seen = Object.keys(ratings).length;
      const pct = bank.cards.length ? Math.round((seen / bank.cards.length) * 100) : 0;
      const active = bank.id === state.selectedBankId ? 'active' : '';
      return `<button type="button" class="bank-item ${active}" data-bank="${esc(bank.id)}" style="margin-bottom:6px">
        <span class="b-top"><span>${esc(bank.label)}</span><span class="b-count">${seen}/${bank.cards.length}</span></span>
        <span class="b-desc">${esc(bank.description)}</span>
        <span class="b-progress"><i style="width:${pct}%"></i></span>
      </button>`;
    }).join('');
  }

  function renderStudyStats() {
    const el = document.getElementById('study-stats');
    if (!el) return;
    const bank = currentBank();
    if (!bank) { el.innerHTML = ''; return; }
    const ratings = state.study[bank.id] || {};
    const seen = Object.keys(ratings).length;
    const known = Object.values(ratings).filter((r) => r === 'good' || r === 'easy').length;
    const again = Object.values(ratings).filter((r) => r === 'again').length;
    el.innerHTML = `<div class="study-stats">
      <div class="study-stat"><div class="s-val">${seen}</div><div class="s-label">Seen / ${bank.cards.length}</div></div>
      <div class="study-stat"><div class="s-val" style="color:var(--green)">${known}</div><div class="s-label">Known</div></div>
      <div class="study-stat"><div class="s-val" style="color:var(--red)">${again}</div><div class="s-label">Needs work</div></div>
    </div>`;
  }

  function revealStudyCard() {
    const session = state.studySession;
    if (!session || session.revealed || session.pos >= session.queue.length) return;
    session.revealed = true;
    renderStudyMain();
  }

  function rateStudyCard(rating) {
    const session = state.studySession;
    if (!session || !session.revealed || session.pos >= session.queue.length) return;
    const bank = state.banks.find((b) => b.id === session.bankId);
    if (!bank) return;
    const cardIndex = session.queue[session.pos];
    if (!state.study[bank.id]) state.study[bank.id] = {};
    state.study[bank.id][String(cardIndex)] = rating;
    saveStore(LS.study, state.study);
    session.reviewed += 1;
    session.counts[rating] = (session.counts[rating] || 0) + 1;
    if (rating === 'again') {
      const target = Math.min(session.queue.length, session.pos + 5);
      session.queue.splice(target, 0, cardIndex);
    }
    session.pos += 1;
    session.revealed = false;
    renderBankList();
    renderStudyStats();
    renderStudyMain();
  }

  function renderStudyMain() {
    const main = document.getElementById('study-main');
    if (!main) return;
    const session = state.studySession;
    const bank = session ? state.banks.find((b) => b.id === session.bankId) : null;
    if (!session || !bank || !bank.cards.length) {
      main.innerHTML = `<div class="empty-state"><strong>No study deck available</strong></div>`;
      return;
    }
    if (session.pos >= session.queue.length) {
      main.innerHTML = `
        <div class="study-wrap">
          <div class="study-card">
            <div class="study-done">
              <div class="done-rule" aria-hidden="true"></div>
              <h2>Round complete</h2>
              <p>You reviewed ${session.reviewed} card${session.reviewed === 1 ? '' : 's'} in the ${esc(bank.label)} deck.</p>
              <div class="done-stats">
                <span class="badge" style="color:var(--red)">Again ${session.counts.again}</span>
                <span class="badge amber">Hard ${session.counts.hard}</span>
                <span class="badge green">Good ${session.counts.good}</span>
                <span class="badge violet">Easy ${session.counts.easy}</span>
              </div>
              <div class="study-actions" style="justify-content:center">
                <button type="button" class="btn btn-primary" id="btn-new-round">Start a new round</button>
                <a class="btn" href="#/projects">Back to projects</a>
              </div>
            </div>
          </div>
        </div>`;
      const again = document.getElementById('btn-new-round');
      if (again) again.addEventListener('click', () => { startStudySession(bank.id); renderStudyMain(); });
      return;
    }
    const card = bank.cards[session.queue[session.pos]];
    const ratings = state.study[bank.id] || {};
    const seen = Object.keys(ratings).length;
    const pct = session.queue.length ? Math.min(100, Math.round((session.pos / session.queue.length) * 100)) : 0;
    const backHtml = session.revealed
      ? `<div class="card-divider">Answer</div>
         <div class="card-back md-body">${mdBlock(card.back)}</div>
         <div class="rate-row">
           <button type="button" class="rate-btn again" data-rate="again"><strong>Again</strong><span>1 · soon</span></button>
           <button type="button" class="rate-btn hard" data-rate="hard"><strong>Hard</strong><span>2</span></button>
           <button type="button" class="rate-btn good" data-rate="good"><strong>Good</strong><span>3</span></button>
           <button type="button" class="rate-btn easy" data-rate="easy"><strong>Easy</strong><span>4</span></button>
         </div>`
      : `<div class="study-actions">
           <button type="button" class="btn btn-primary" id="btn-reveal">Show answer <span class="kbd">Space</span></button>
         </div>`;
    main.innerHTML = `
      <div class="study-wrap">
        <div class="study-topline">
          <span class="badge teal">${esc(bank.label)}</span>
          <span class="muted" style="font-size:11.5px">Card ${session.pos + 1} of ${session.queue.length} · ${seen}/${bank.cards.length} seen</span>
          <div class="study-progress"><i style="width:${pct}%"></i></div>
        </div>
        <div class="study-card">
          <div class="card-tag">${esc(SOURCE_LABELS[card.source] || card.source)} · recall</div>
          <div class="card-front md-body">${mdBlock(card.front)}</div>
          ${backHtml}
        </div>
        <div class="study-shortcuts">
          <span><span class="kbd">Space</span> reveal</span>
          <span><span class="kbd">1</span> Again</span>
          <span><span class="kbd">2</span> Hard</span>
          <span><span class="kbd">3</span> Good</span>
          <span><span class="kbd">4</span> Easy</span>
        </div>
      </div>`;
    const revealBtn = document.getElementById('btn-reveal');
    if (revealBtn) revealBtn.addEventListener('click', revealStudyCard);
    main.querySelectorAll('[data-rate]').forEach((btn) => {
      btn.addEventListener('click', () => rateStudyCard(btn.dataset.rate));
    });
    enhanceMarkdown(main);
    // If the answer contains code blocks, keep the card scrolled to the top.
    if (session.revealed) main.scrollTop = 0;
  }

  function showStudy() {
    if (state.mounted !== 'study') buildStudyShell();
    const requested = state.selectedBankId;
    let bank = requested ? state.banks.find((b) => b.id === requested) : null;
    if (!bank) bank = currentBank();
    if (!bank) { renderStudyMain(); return; }
    if (state.selectedBankId !== bank.id) state.selectedBankId = bank.id;
    if (!state.studySession || state.studySession.bankId !== bank.id) startStudySession(bank.id);
    renderBankList();
    renderStudyStats();
    renderStudyMain();
  }

  // ------------------------------------------------------------- references
  function buildRefsShell() {
    document.getElementById('view-root').innerHTML = `
      <div class="refs-layout">
        <aside class="sidebar">
          <div class="sidebar-head">
            <div class="sidebar-title-row">
              <span class="sidebar-title">Reference Library</span>
              <span class="sidebar-sub" id="ref-count-label"></span>
            </div>
            <div class="search-wrap">
              <input id="ref-search" class="input" type="search" placeholder="Search references…" autocomplete="off" spellcheck="false">
              <button class="search-clear" id="ref-search-clear" type="button" title="Clear search" hidden>×</button>
            </div>
          </div>
          <div class="sidebar-list" id="ref-cats"></div>
        </aside>
        <section class="refs-main" id="refs-main"></section>
      </div>`;
    state.mounted = 'references';
    const input = document.getElementById('ref-search');
    const clear = document.getElementById('ref-search-clear');
    input.value = state.filters.refQuery;
    syncClearButton(input, clear);
    const refresh = () => { renderRefCats(); renderRefsMain(); };
    input.addEventListener('input', () => {
      state.filters.refQuery = input.value;
      syncClearButton(input, clear);
      refresh();
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        input.value = '';
        state.filters.refQuery = '';
        syncClearButton(input, clear);
        refresh();
      }
    });
    clear.addEventListener('click', () => {
      input.value = '';
      state.filters.refQuery = '';
      syncClearButton(input, clear);
      input.focus();
      refresh();
    });
    document.getElementById('ref-cats').addEventListener('click', (e) => {
      const btn = e.target.closest('[data-cat]');
      if (!btn) return;
      state.filters.refCategory = btn.dataset.cat;
      refresh();
    });
  }

  function renderRefCats() {
    const el = document.getElementById('ref-cats');
    if (!el) return;
    const totalAll = state.references.reduce((n, c) => n + c.entries.length, 0);
    let html = `<button type="button" class="ref-cat-item ${state.filters.refCategory === 'all' ? 'active' : ''}" data-cat="all">
      <span class="c-name">All references</span><span class="c-n">${totalAll}</span>
    </button>`;
    html += state.references.map((cat) => {
      const active = state.filters.refCategory === cat.title ? 'active' : '';
      return `<button type="button" class="ref-cat-item ${active}" data-cat="${esc(cat.title)}">
        <span class="c-name">${esc(cat.title)}</span><span class="c-n">${cat.entries.length}</span>
      </button>`;
    }).join('');
    el.innerHTML = html;
  }

  function renderRefsMain() {
    const main = document.getElementById('refs-main');
    if (!main) return;
    const q = state.filters.refQuery.trim().toLowerCase();
    const selected = state.filters.refCategory;
    const totalAll = state.references.reduce((n, c) => n + c.entries.length, 0);
    const groups = [];
    for (const cat of state.references) {
      if (selected !== 'all' && cat.title !== selected) continue;
      const entries = cat.entries.filter((e) => {
        if (!q) return true;
        return [e.title, e.url, e.description].some((field) => String(field).toLowerCase().includes(q));
      });
      if (entries.length) groups.push({ title: cat.title, entries });
    }
    const total = groups.reduce((n, g) => n + g.entries.length, 0);
    const label = document.getElementById('ref-count-label');
    if (label) label.textContent = `${total} / ${totalAll}`;
    const groupsHtml = groups.map((g) => `
      <section class="ref-category">
        <h2>${esc(g.title)} <span class="count">${g.entries.length}</span></h2>
        <div class="ref-cards">
          ${g.entries.map((entry) => `
            <a class="ref-card" href="${esc(resolveRefUrl(entry.url))}" target="_blank" rel="noopener noreferrer">
              <span class="rc-title">${esc(entry.title)}</span>
              ${entry.url && entry.url !== entry.title ? `<span class="rc-url">${esc(entry.url)}</span>` : ''}
              ${entry.description ? `<span class="rc-desc">${esc(entry.description)}</span>` : ''}
            </a>`).join('')}
        </div>
      </section>`).join('');
    main.innerHTML = `
      <div class="refs-inner">
        <div class="refs-head">
          <h1>Reference Library</h1>
          <p>${total} curated ${total === 1 ? 'entry' : 'entries'} across ${groups.length} ${groups.length === 1 ? 'category' : 'categories'} · ${totalAll} total in the collection.</p>
        </div>
        ${groupsHtml || `<div class="empty-state"><strong>No references found</strong><span>Try a different search or category.</span></div>`}
      </div>`;
  }

  function showReferences() {
    if (state.mounted !== 'references') buildRefsShell();
    renderRefCats();
    renderRefsMain();
  }

  // ------------------------------------------------------------- global hooks
  document.addEventListener('click', (e) => {
    if (!e.target.closest('.menu-wrap')) closeMoreMenu();
  });

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      closeMoreMenu();
      if (state.briefOpen) setBriefOpen(false);
    }
  });

  document.addEventListener('keydown', (e) => {
    if (state.view !== 'study') return;
    const target = e.target;
    const tag = target && target.tagName ? target.tagName.toLowerCase() : '';
    if (tag === 'input' || tag === 'textarea' || tag === 'select' || (target && target.isContentEditable)) return;
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const session = state.studySession;
    if (!session) return;
    if (e.code === 'Space' || e.key === ' ') {
      if (session.pos < session.queue.length && !session.revealed) {
        e.preventDefault();
        revealStudyCard();
      } else if (session.revealed) {
        e.preventDefault();
      }
      return;
    }
    const map = { '1': 'again', '2': 'hard', '3': 'good', '4': 'easy' };
    if (map[e.key] && session.revealed) {
      e.preventDefault();
      rateStudyCard(map[e.key]);
    }
  });

  window.addEventListener('resize', () => {
    if (state.editor) {
      try { state.editor.refresh(); } catch (_err) { /* noop */ }
    }
  });

  window.addEventListener('beforeunload', flushDrafts);

  async function boot() {
    try {
      await initWasm();
      const meta = wasmCall({ action: 'meta' });
      const projects = wasmCall({ action: 'projects' });
      const articles = wasmCall({ action: 'articles' });
      const cards = wasmCall({ action: 'cards' });
      const refs = wasmCall({ action: 'references' });

      state.meta = meta;
      state.projects = projects.projects || [];
      state.projects.forEach((p) => state.projectsByCode.set(p.code, p));
      state.articles = articles.articles || [];
      state.articles.forEach((a) => state.articlesById.set(a.id, a));
      state.articleCategories = articles.categories || [];
      state.banks = cards.banks || [];
      state.references = refs.categories || [];
      updateCounts();

      window.addEventListener('hashchange', handleRoute);
      if (!location.hash) {
        history.replaceState(null, '', '#/projects');
      }
      handleRoute();
    } catch (err) {
      const root = document.getElementById('view-root');
      if (root) {
        root.innerHTML = `<div class="boot-screen"><div>
          <div class="boot-title">Could not load the WASM core</div>
          <div class="boot-sub">${esc(err && err.message ? err.message : err)}<br>Make sure <code>rust_practice_web.wasm</code> is served next to <code>index.html</code>.</div>
        </div></div>`;
      }
      console.error('boot failed', err);
    }
  }

  boot();
})();
