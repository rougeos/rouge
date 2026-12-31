// Renderer controller for the web preview shell.

const btnBack = document.getElementById("btn-back");
const btnForward = document.getElementById("btn-forward");
const metaTask = document.getElementById("meta-task");
const metaBranch = document.getElementById("meta-branch");
const metaRoute = document.getElementById("meta-route");
const viewportGroup = document.getElementById("viewport-group");
const themeGroup = document.getElementById("theme-group");
const btnReload = document.getElementById("btn-reload");
const btnDevTools = document.getElementById("btn-devtools");
const btnThread = document.getElementById("btn-thread");
const threadCountBadge = document.getElementById("thread-count");
const previewStage = document.getElementById("preview-stage");
const serverBanner = document.getElementById("server-banner");
const webview = document.getElementById("preview-webview");
const linkTarget = document.getElementById("link-target");
const threadPane = document.getElementById("thread-pane");
const threadIteration = document.getElementById("thread-iteration");
const threadList = document.getElementById("thread-list");
const threadForm = document.getElementById("thread-form");
const threadInput = document.getElementById("thread-input");
const composerError = document.getElementById("composer-error");
const btnSend = document.getElementById("btn-send");

let webviewReady = false;
let currentOrigin = "";
let sending = false;

function formatRelativeTime(epochSeconds) {
  if (!Number.isFinite(epochSeconds)) {
    return "";
  }
  const diffSec = Math.max(0, Math.floor(Date.now() / 1000) - epochSeconds);
  if (diffSec < 60) {
    return "just now";
  }
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) {
    return `${mins}m ago`;
  }
  const hours = Math.floor(mins / 60);
  if (hours < 24) {
    return `${hours}h ago`;
  }
  const days = Math.floor(hours / 24);
  if (days < 7) {
    return `${days}d ago`;
  }
  return new Date(epochSeconds * 1000).toISOString().slice(0, 10);
}

function setActiveSegment(groupEl, attrName, value) {
  for (const btn of groupEl.querySelectorAll(".seg-btn")) {
    const isActive = btn.getAttribute(attrName) === value;
    btn.classList.toggle("is-active", isActive);
    btn.setAttribute("aria-pressed", String(isActive));
  }
}

function showBanner(text, isError = false) {
  if (!text) {
    serverBanner.hidden = true;
    serverBanner.textContent = "";
    serverBanner.classList.remove("is-error");
    return;
  }
  serverBanner.hidden = false;
  serverBanner.textContent = text;
  serverBanner.classList.toggle("is-error", isError);
}

function renderThread(payload) {
  const entries = Array.isArray(payload?.entries) ? payload.entries : [];
  const wasNearBottom =
    threadList.scrollHeight - threadList.scrollTop - threadList.clientHeight <
    48;

  threadList.textContent = "";

  if (payload?.error) {
    const errEl = document.createElement("div");
    errEl.className = "thread-empty";
    errEl.textContent = payload.error;
    threadList.appendChild(errEl);
  } else if (entries.length === 0) {
    const empty = document.createElement("div");
    empty.className = "thread-empty";
    empty.textContent =
      "No thread entries yet. Leave feedback below to start the design round.";
    threadList.appendChild(empty);
  }

  let latestIter;
  for (let i = entries.length - 1; i >= 0; i--) {
    if (
      entries[i].kind === "iteration" &&
      Number.isInteger(entries[i].iteration)
    ) {
      latestIter = entries[i].iteration;
      break;
    }
  }

  if (Number.isInteger(latestIter)) {
    threadIteration.hidden = false;
    threadIteration.textContent = `Iteration ${latestIter}`;
  } else {
    threadIteration.hidden = true;
  }

  if (entries.length > 0) {
    threadCountBadge.hidden = false;
    threadCountBadge.textContent = String(entries.length);
  } else {
    threadCountBadge.hidden = true;
  }

  for (const entry of entries) {
    const who = entry.who === "owner" ? "You" : "Agent";
    const when = formatRelativeTime(entry.at);

    if (entry.kind === "state") {
      const stateEl = document.createElement("div");
      stateEl.className = "thread-state";
      stateEl.setAttribute("role", "listitem");
      stateEl.textContent = `${who} · ${entry.lines.join(" ")} · ${when}`;
      threadList.appendChild(stateEl);
      continue;
    }

    const isLatest =
      entry.kind === "iteration" && entry.iteration === latestIter;
    const item = document.createElement("div");
    item.className = "thread-entry";
    item.setAttribute("role", "listitem");
    if (entry.kind === "iteration") {
      item.classList.add("is-iteration");
      if (isLatest) {
        item.classList.add("is-latest");
      }
    }

    const head = document.createElement("div");
    head.className = "thread-entry-head";

    const whoEl = document.createElement("span");
    whoEl.className = "thread-who";
    whoEl.textContent = who;
    head.appendChild(whoEl);

    if (entry.kind === "iteration" && Number.isInteger(entry.iteration)) {
      const badge = document.createElement("span");
      badge.className = `thread-badge${isLatest ? " is-latest" : ""}`;
      badge.textContent = isLatest
        ? `Iteration ${entry.iteration} · Latest`
        : `Iteration ${entry.iteration}`;
      head.appendChild(badge);
    }

    const whenEl = document.createElement("span");
    whenEl.className = "thread-when";
    whenEl.textContent = when;
    whenEl.title = entry.stamp || "";
    head.appendChild(whenEl);
    item.appendChild(head);

    const first = document.createElement("div");
    first.className = "thread-line";
    first.textContent = entry.lines[0] ?? "";
    item.appendChild(first);

    for (const extra of entry.lines.slice(1)) {
      const row = document.createElement("div");
      row.className = "thread-further";
      const dot = document.createElement("span");
      dot.className = "thread-dot";
      dot.textContent = "•";
      const text = document.createElement("span");
      text.textContent = extra;
      row.appendChild(dot);
      row.appendChild(text);
      item.appendChild(row);
    }

    threadList.appendChild(item);
  }

  if (wasNearBottom) {
    threadList.scrollTop = threadList.scrollHeight;
  }
}

async function submitReply() {
  if (sending) {
    return;
  }
  const text = threadInput.value.trim();
  if (!text) {
    return;
  }
  sending = true;
  btnSend.disabled = true;
  composerError.hidden = true;
  composerError.textContent = "";

  try {
    const res = await window.previewApi.sendReply(text);
    if (!res?.ok) {
      composerError.hidden = false;
      composerError.textContent = res?.error || "Failed to send reply";
      return;
    }
    threadInput.value = "";
    const latest = await window.previewApi.getThread();
    renderThread(latest);
    threadList.scrollTop = threadList.scrollHeight;
  } catch (err) {
    composerError.hidden = false;
    composerError.textContent =
      err instanceof Error ? err.message : String(err);
  } finally {
    sending = false;
    btnSend.disabled = false;
  }
}

// Viewport presets
viewportGroup.addEventListener("click", event => {
  const btn = event.target.closest("[data-viewport]");
  if (!btn) {
    return;
  }
  const mode = btn.getAttribute("data-viewport");
  previewStage.setAttribute("data-viewport", mode);
  setActiveSegment(viewportGroup, "data-viewport", mode);
});

// Appearance switcher
themeGroup.addEventListener("click", event => {
  const btn = event.target.closest("[data-theme]");
  if (!btn) {
    return;
  }
  const source = btn.getAttribute("data-theme");
  setActiveSegment(themeGroup, "data-theme", source);
  void window.previewApi.setTheme(source).catch(console.error);
});

function syncRouteFromUrl(url) {
  if (!url || !currentOrigin) {
    return;
  }
  try {
    const parsed = new URL(url);
    if (parsed.origin === currentOrigin) {
      const route = `${parsed.pathname || "/"}${parsed.search}${parsed.hash}`;
      metaRoute.textContent = route;
      metaRoute.title = route;
    }
  } catch {
    // Ignore non-URL navigation events.
  }
}

function applyNavState(state) {
  btnBack.disabled = !state?.canGoBack;
  btnForward.disabled = !state?.canGoForward;
  if (state?.url) {
    syncRouteFromUrl(state.url);
  }
}

async function refreshNavState() {
  try {
    const state = await window.previewApi.getNavState();
    applyNavState(state);
  } catch {
    // Ignore transient IPC errors while closing.
  }
}

// Toolbar actions
btnBack.addEventListener("click", () => {
  if (!webviewReady || btnBack.disabled) {
    return;
  }
  void window.previewApi.goBack();
});

btnForward.addEventListener("click", () => {
  if (!webviewReady || btnForward.disabled) {
    return;
  }
  void window.previewApi.goForward();
});

btnReload.addEventListener("click", () => {
  if (webviewReady) {
    webview.reload();
  }
});

btnDevTools.addEventListener("click", () => {
  if (!webviewReady) {
    return;
  }
  const id = webview.getWebContentsId();
  void window.previewApi.toggleDevTools(id).catch(console.error);
});

btnThread.addEventListener("click", () => {
  const collapsed = threadPane.classList.toggle("is-collapsed");
  const isOpen = !collapsed;
  btnThread.classList.toggle("is-active", isOpen);
  btnThread.setAttribute("aria-pressed", String(isOpen));
});

// Composer submission
threadForm.addEventListener("submit", event => {
  event.preventDefault();
  void submitReply();
});

threadInput.addEventListener("keydown", event => {
  if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
    event.preventDefault();
    void submitReply();
  }
});

window.addEventListener("keydown", event => {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "r") {
    event.preventDefault();
    if (webviewReady) {
      webview.reload();
    }
  }
});

// Electron resolves relative links in the guest, including links inside frames.
function clearLinkTarget() {
  linkTarget.textContent = "";
}

webview.addEventListener("update-target-url", event => {
  linkTarget.textContent = event.url || "";
});
webview.addEventListener("mouseleave", clearLinkTarget);
webview.addEventListener("render-process-gone", clearLinkTarget);
window.addEventListener("blur", clearLinkTarget);

// Webview lifecycle
webview.addEventListener("did-start-navigation", event => {
  if (event.isMainFrame) {
    clearLinkTarget();
  }
});

webview.addEventListener("dom-ready", () => {
  webviewReady = true;
  showBanner("");
  void refreshNavState();
});

webview.addEventListener("did-navigate", event => {
  syncRouteFromUrl(event.url);
  void refreshNavState();
});

webview.addEventListener("did-navigate-in-page", event => {
  if (event.isMainFrame !== false) {
    syncRouteFromUrl(event.url);
  }
  void refreshNavState();
});

webview.addEventListener("did-finish-load", () => {
  void refreshNavState();
});

webview.addEventListener("did-fail-load", event => {
  if (event.errorCode === -3) {
    return; // ERR_ABORTED on rapid reload/navigation.
  }
  showBanner(
    `Preview failed to load (${event.errorDescription || event.errorCode})`,
    true
  );
});

// Initial bootstrap
async function init() {
  const cfg = await window.previewApi.getConfig();
  metaTask.textContent = cfg.taskId;
  metaBranch.textContent = cfg.branch;
  metaBranch.title = cfg.branch;
  metaRoute.textContent = cfg.route;
  metaRoute.title = cfg.route;
  document.title = `${cfg.taskId} — ${cfg.title} (${cfg.branch})`;
  setActiveSegment(themeGroup, "data-theme", cfg.theme || "system");

  if (cfg.platform && cfg.platform !== "darwin") {
    btnBack.title = "Back (Alt+←)";
    btnForward.title = "Forward (Alt+→)";
    btnReload.title = "Reload preview (Ctrl+R)";
  }

  try {
    currentOrigin = new URL(cfg.url).origin;
  } catch {
    currentOrigin = "";
  }

  applyNavState(cfg.navState);
  window.previewApi.onNavState(state => {
    applyNavState(state);
  });

  showBanner(cfg.isPage ? "Loading preview…" : "Starting dev server…");
  webview.src = cfg.url;

  const initialThread = await window.previewApi.getThread();
  renderThread(initialThread);
  threadList.scrollTop = threadList.scrollHeight;

  window.previewApi.onThreadUpdate(payload => {
    renderThread(payload);
  });

  window.previewApi.onServerStatus(status => {
    if (status?.state === "ready") {
      showBanner("");
      if (!webviewReady && webview.src !== cfg.url) {
        webview.src = cfg.url;
      }
    } else if (status?.state === "error") {
      showBanner(status.message || "Dev server stopped", true);
    } else if (status?.state === "starting") {
      showBanner(cfg.isPage ? "Loading preview…" : "Starting dev server…");
    }
  });
}

void init();
