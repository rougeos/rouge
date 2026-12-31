// Electron main process for Rouge's one-click web preview window.
//
// Hygiene guarantees:
// - Calls app.setPath(...) for userData, sessionData, logs, and crashDumps inside
//   <main>/build/preview/electron-userdata/<TID> BEFORE app.whenReady().
// - Starts local Vite projects (web worktrees or external pages) through vite-runner.mjs on a freshly
//   allocated 127.0.0.1 ephemeral port in its own process group.
// - Kills the entire Vite process group on normal close, SIGTERM, SIGINT, AND
//   automatically via vite-runner.mjs if Electron itself is SIGKILL'd.
// - Writes build/preview/<TID>/status.json atomically for the Tasks app.

import {execFile, spawn} from "node:child_process";
import {existsSync, mkdirSync, readFileSync, statSync, watch} from "node:fs";
import http from "node:http";
import net from "node:net";
import {dirname, join} from "node:path";
import {createInterface} from "node:readline";
import {setTimeout as sleep} from "node:timers/promises";
import {fileURLToPath} from "node:url";
import {
  app,
  BrowserWindow,
  ipcMain,
  Menu,
  nativeTheme,
  shell,
  webContents,
} from "electron";
import {
  buildLocalPreviewUrl,
  findTaskFile,
  isValidBranch,
  isValidRoute,
  normalizeTaskId,
  parseTaskThread,
  readPageTarget,
  readStatus,
  writeStatusAtomic,
} from "./lib.mjs";

const here = dirname(fileURLToPath(import.meta.url));

function parseCliArgs(argv) {
  const opts = {
    task: "",
    title: "",
    branch: "",
    route: "/",
    worktree: "",
    pageKey: "",
    pageLabel: "",
    smoke: false,
    main: "",
    status: "",
    tasksDir: "",
    tool: "",
    background: false,
    headlessTest: false,
    headlessHoldMs: 0,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    switch (a) {
      case "--task":
        opts.task = argv[++i] ?? "";
        break;
      case "--title":
        opts.title = argv[++i] ?? "";
        break;
      case "--branch":
        opts.branch = argv[++i] ?? "";
        break;
      case "--route":
        opts.route = argv[++i] ?? "/";
        break;
      case "--page-key":
        opts.pageKey = argv[++i] ?? "";
        break;
      case "--page-label":
        opts.pageLabel = argv[++i] ?? "";
        break;
      case "--headless-smoke":
        opts.smoke = opts.headlessTest = true;
        break;
      case "--worktree":
        opts.worktree = argv[++i] ?? "";
        break;
      case "--main":
        opts.main = argv[++i] ?? "";
        break;
      case "--status":
        opts.status = argv[++i] ?? "";
        break;
      case "--tasks-dir":
        opts.tasksDir = argv[++i] ?? "";
        break;
      case "--tool":
        opts.tool = argv[++i] ?? "";
        break;
      case "--background":
        opts.background = true;
        break;
      case "--headless-test":
        opts.headlessTest = true;
        break;
      case "--headless-hold-ms":
        opts.headlessHoldMs = Number.parseInt(argv[++i] ?? "0", 10) || 0;
        break;
      default:
        break;
    }
  }
  return opts;
}

const opts = parseCliArgs(process.argv.slice(2));
const taskId = normalizeTaskId(opts.task);

const isPage = opts.branch === "@page";
const targetValid = isPage
  ? !!opts.pageKey
  : isValidBranch(opts.branch) && !!opts.worktree;

if (
  !taskId ||
  !targetValid ||
  !isValidRoute(opts.route) ||
  !opts.main ||
  !opts.status
) {
  process.stderr.write(
    "[web-preview] invalid arguments: missing task, preview target, main checkout or status file\n"
  );
  process.exit(2);
}

const tasksDir = opts.tasksDir || join(opts.main, "tasks");
const toolPath = opts.tool || join(opts.main, "tools", "task");
const targetLabel = isPage ? opts.pageLabel : opts.branch;
const title = opts.title || taskId;

// Redirect all Electron runtime state inside <main>/build/ BEFORE app.whenReady().
const userDataDir = join(
  opts.main,
  "build",
  "preview",
  "electron-userdata",
  taskId
);
const sessionDataDir = join(userDataDir, "session");
const logsDir = join(userDataDir, "logs");
const crashDumpsDir = join(userDataDir, "crashes");
mkdirSync(sessionDataDir, {recursive: true});
mkdirSync(logsDir, {recursive: true});
mkdirSync(crashDumpsDir, {recursive: true});
app.setPath("userData", userDataDir);
app.setPath("sessionData", sessionDataDir);
app.setPath("logs", logsDir);
app.setPath("crashDumps", crashDumpsDir);

if (opts.headlessTest && process.platform === "darwin" && app.dock) {
  app.dock.hide();
}

function nowSeconds() {
  return Math.floor(Date.now() / 1000);
}

function putStatus(state, extra = {}) {
  const record = {
    state,
    branch: opts.branch,
    route: opts.route,
    ...(isPage ? {pageKey: opts.pageKey} : {}),
    since: nowSeconds(),
    ...extra,
  };
  writeStatusAtomic(opts.status, record);
}

function markClosedIfMine() {
  const current = readStatus(opts.status);
  if (!current || current.pid !== process.pid) {
    return;
  }
  writeStatusAtomic(opts.status, {
    state: "closed",
    branch: opts.branch,
    since: nowSeconds(),
  });
}

function allocateFreePort() {
  return new Promise((resolve, reject) => {
    const server = net.createServer();
    server.unref();
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const addr = server.address();
      const port = typeof addr === "object" && addr ? addr.port : 0;
      server.close(err => {
        if (err) {
          reject(err);
        } else {
          resolve(port);
        }
      });
    });
  });
}

function probeHttpReady(url, signal, onConnect) {
  return new Promise(resolve => {
    const req = http.get(url, {signal}, res => {
      res.resume();
      // Any HTTP response means Vite is listening and serving (even a 500 error overlay).
      resolve(res.statusCode !== undefined);
    });
    req.once("socket", socket => socket.once("connect", onConnect));
    req.once("error", () => resolve(false));
  });
}

let viteRunner = null;
let vitePgid = 0;
let vitePort = 0;
let previewUrl = "";
let mainWindow = null;
let guestWebContentsId = null;
let appMenu = null;
let taskWatcher = null;
let taskPollTimer = null;
let lastThreadKey = "";
let shuttingDown = false;
const viteLogTail = [];

function recordViteOutput(line) {
  if (!isPage && line.trim()) {
    viteLogTail.push(line);
    if (viteLogTail.length > 40) {
      viteLogTail.shift();
    }
  }
}

function startViteRunner(port, webDir) {
  const runnerScript = join(here, "vite-runner.mjs");
  const env = {...process.env};
  // Use bundled request metadata for local website previews, even offline.
  if (!isPage) {
    env.CLOUDFLARE_CF_FETCH_ENABLED = "false";
  }
  delete env.ELECTRON_RUN_AS_NODE;

  const child = spawn(
    "node",
    [
      runnerScript,
      "--parent-pid",
      String(process.pid),
      "--cwd",
      webDir,
      "--port",
      String(port),
      ...(isPage ? ["--project-vite"] : []),
    ],
    {
      cwd: webDir,
      env,
      stdio: ["pipe", "pipe", "pipe"],
    }
  );

  viteRunner = child;
  // The supervisor writes the group id before forwarding any project logs.
  // Only its first stdout line identifies the group we may need to stop.
  let first = true;
  createInterface({input: child.stdout}).on("line", line => {
    if (first) {
      first = false;
      const control = /^__VITE_PGID__:(\d+)$/.exec(line);
      if (control) {
        vitePgid = Number(control[1]);
      }
      return;
    }
    recordViteOutput(line);
  });
  createInterface({input: child.stderr}).on("line", recordViteOutput);

  child.on("exit", (code, signal) => {
    if (!shuttingDown && mainWindow && !mainWindow.isDestroyed()) {
      mainWindow.webContents.send("preview:server-status", {
        state: "error",
        message: `Vite dev server exited (${code ?? signal ?? "unknown"})`,
      });
    }
  });

  return child;
}

// A cold homepage can take tens of seconds to compile on the first request.
// Retry refused connections, but let that first render use the remaining time
// instead of cancelling it and starting another render every 1.5 seconds.
async function waitForViteReady(child, url) {
  const started = performance.now();
  const elapsed = () => Math.round(performance.now() - started);
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 120_000);
  const onExit = () => controller.abort();
  child.once("exit", onExit);
  let connected;
  const onConnect = () => {
    connected ??= elapsed();
  };
  try {
    while (!controller.signal.aborted) {
      if (await probeHttpReady(url, controller.signal, onConnect)) {
        console.log(
          `[web-preview] Vite connected after ${connected} ms, first response after ${elapsed()} ms`
        );
        return;
      }
      if (!controller.signal.aborted) {
        await sleep(200);
      }
    }
    if (child.exitCode !== null || child.signalCode !== null) {
      const tail = viteLogTail.slice(-3).join(" | ");
      const info = `code=${child.exitCode} signal=${child.signalCode}`;
      throw new Error(
        `Vite exited before becoming ready (${info})${tail ? `: ${tail}` : ""}`
      );
    }
    const stage =
      connected === undefined ? "Vite to start" : "the first page response";
    throw new Error(`Timed out after 120 seconds waiting for ${stage}.`);
  } finally {
    clearTimeout(timer);
    child.removeListener("exit", onExit);
  }
}

function stopViteCleanly() {
  return new Promise(resolve => {
    const runner = viteRunner;
    viteRunner = null;
    const pgid = vitePgid;
    vitePgid = 0;

    if (!runner || runner.exitCode !== null || runner.signalCode !== null) {
      if (pgid > 1) {
        try {
          process.kill(-pgid, "SIGKILL");
        } catch {
          /* gone */
        }
      }
      resolve();
      return;
    }

    let finished = false;
    const done = () => {
      if (finished) {
        return;
      }
      finished = true;
      clearTimeout(hardTimer);
      resolve();
    };

    runner.once("exit", done);
    try {
      runner.stdin?.end();
    } catch {
      // Ignore broken pipe.
    }
    try {
      runner.kill("SIGTERM");
    } catch {
      // Runner may already have exited.
    }

    const hardTimer = setTimeout(() => {
      if (pgid > 1) {
        try {
          process.kill(-pgid, "SIGKILL");
        } catch {
          /* gone */
        }
      }
      try {
        runner.kill("SIGKILL");
      } catch {
        /* gone */
      }
      done();
    }, 2200);
  });
}

function readCurrentThread() {
  const filePath = findTaskFile(tasksDir, taskId);
  if (!filePath) {
    return {entries: [], error: `Task file for ${taskId} not found in tasks/`};
  }
  try {
    const text = readFileSync(filePath, "utf8");
    const parsed = parseTaskThread(text);
    return {
      entries: parsed.entries,
      error: parsed.malformed
        ? "Thread section could not be parsed cleanly."
        : "",
      updatedAt: Date.now(),
    };
  } catch (err) {
    return {
      entries: [],
      error: err instanceof Error ? err.message : String(err),
    };
  }
}

function pushThreadIfChanged(force = false) {
  const filePath = findTaskFile(tasksDir, taskId);
  let key = "missing";
  if (filePath) {
    try {
      const st = statSync(filePath);
      key = `${filePath}:${st.ino}:${st.size}:${st.mtimeMs}`;
    } catch {
      key = "unreadable";
    }
  }
  if (!force && key === lastThreadKey) {
    return;
  }
  lastThreadKey = key;
  if (mainWindow && !mainWindow.isDestroyed()) {
    mainWindow.webContents.send("preview:thread-updated", readCurrentThread());
  }
}

function startTaskWatching() {
  if (existsSync(tasksDir)) {
    try {
      taskWatcher = watch(
        tasksDir,
        {persistent: false},
        (_eventType, filename) => {
          if (!filename || String(filename).startsWith(taskId)) {
            pushThreadIfChanged(false);
          }
        }
      );
      taskWatcher.on("error", () => {
        // Fallback polling timer remains active.
      });
    } catch {
      // Fallback polling timer remains active.
    }
  }
  taskPollTimer = setInterval(() => pushThreadIfChanged(false), 2000);
  taskPollTimer.unref();
}

function stopTaskWatching() {
  if (taskWatcher) {
    try {
      taskWatcher.close();
    } catch {
      /* ignore */
    }
    taskWatcher = null;
  }
  if (taskPollTimer) {
    clearInterval(taskPollTimer);
    taskPollTimer = null;
  }
}

function sendOwnerReply(text) {
  return new Promise(resolve => {
    const cleaned = String(text ?? "").trim();
    if (!cleaned) {
      resolve({ok: false, error: "Reply cannot be empty."});
      return;
    }
    execFile(
      "python3",
      [toolPath, "--dir", tasksDir, "thread", "owner", taskId, cleaned],
      {cwd: opts.main, timeout: 15_000, encoding: "utf8"},
      (err, _stdout, stderr) => {
        if (err) {
          const msg = (
            stderr ||
            err.message ||
            "Failed to write thread reply"
          ).trim();
          resolve({ok: false, error: msg});
          return;
        }
        pushThreadIfChanged(true);
        resolve({ok: true});
      }
    );
  });
}

async function shutdownAndExit(code = 0) {
  if (shuttingDown) {
    return;
  }
  shuttingDown = true;
  stopTaskWatching();
  await stopViteCleanly();
  markClosedIfMine();
  app.exit(code);
}

process.on("SIGTERM", () => {
  void shutdownAndExit(0);
});
process.on("SIGINT", () => {
  void shutdownAndExit(0);
});

app.on("window-all-closed", () => {
  void shutdownAndExit(0);
});

app.on("before-quit", event => {
  if (!shuttingDown) {
    event.preventDefault();
    void shutdownAndExit(0);
  }
});

function getGuestWebContents() {
  if (typeof guestWebContentsId !== "number") {
    return null;
  }
  const target = webContents.fromId(guestWebContentsId);
  if (!target || target.isDestroyed()) {
    return null;
  }
  return target;
}

function getNavigationState(contents = getGuestWebContents()) {
  if (!contents || contents.isDestroyed()) {
    return {canGoBack: false, canGoForward: false, url: ""};
  }
  const history = contents.navigationHistory;
  const canGoBack =
    history && typeof history.canGoBack === "function"
      ? history.canGoBack()
      : typeof contents.canGoBack === "function"
        ? contents.canGoBack()
        : false;
  const canGoForward =
    history && typeof history.canGoForward === "function"
      ? history.canGoForward()
      : typeof contents.canGoForward === "function"
        ? contents.canGoForward()
        : false;
  const url = typeof contents.getURL === "function" ? contents.getURL() : "";
  return {
    canGoBack: Boolean(canGoBack),
    canGoForward: Boolean(canGoForward),
    url: typeof url === "string" ? url : "",
  };
}

function syncMenuNavState(state) {
  if (!appMenu) {
    return;
  }
  const backItem = appMenu.getMenuItemById("nav-back");
  if (backItem) {
    backItem.enabled = Boolean(state.canGoBack);
  }
  const forwardItem = appMenu.getMenuItemById("nav-forward");
  if (forwardItem) {
    forwardItem.enabled = Boolean(state.canGoForward);
  }
}

function pushNavState(contents = getGuestWebContents()) {
  const state = getNavigationState(contents);
  syncMenuNavState(state);
  if (mainWindow && !mainWindow.isDestroyed()) {
    mainWindow.webContents.send("preview:nav-state", state);
  }
  return state;
}

function navigateGuestBack() {
  const target = getGuestWebContents();
  if (!target) {
    return false;
  }
  const history = target.navigationHistory;
  if (
    history &&
    typeof history.canGoBack === "function" &&
    typeof history.goBack === "function"
  ) {
    if (!history.canGoBack()) {
      return false;
    }
    history.goBack();
    return true;
  }
  if (typeof target.canGoBack === "function" && target.canGoBack()) {
    target.goBack();
    return true;
  }
  return false;
}

function navigateGuestForward() {
  const target = getGuestWebContents();
  if (!target) {
    return false;
  }
  const history = target.navigationHistory;
  if (
    history &&
    typeof history.canGoForward === "function" &&
    typeof history.goForward === "function"
  ) {
    if (!history.canGoForward()) {
      return false;
    }
    history.goForward();
    return true;
  }
  if (typeof target.canGoForward === "function" && target.canGoForward()) {
    target.goForward();
    return true;
  }
  return false;
}

function reloadGuest() {
  const target = getGuestWebContents();
  if (!target) {
    return false;
  }
  target.reload();
  return true;
}

function buildEditableCheckScript(skipWhenWebviewFocused) {
  return `(() => {
    let el = document.activeElement;
    while (el && el.shadowRoot && el.shadowRoot.activeElement) {
      el = el.shadowRoot.activeElement;
    }
    if (!el) return false;
    const tag = (el.tagName || "").toUpperCase();
    if (${skipWhenWebviewFocused ? "true" : "false"} && tag === "WEBVIEW") return true;
    if (el.isContentEditable) return true;
    if (tag === "TEXTAREA" || tag === "SELECT") return true;
    if (tag === "INPUT") {
      const type = (el.type || "text").toLowerCase();
      return !["button", "submit", "reset", "checkbox", "radio", "file", "image", "color", "range"].includes(type);
    }
    return false;
  })()`;
}

function attachNavigationShortcuts(
  contents,
  {skipWhenWebviewFocused = false} = {}
) {
  const isMac = process.platform === "darwin";
  const editableCheckJs = buildEditableCheckScript(skipWhenWebviewFocused);

  contents.on("before-input-event", (event, input) => {
    if (input.type !== "keyDown" || input.isAutoRepeat) {
      return;
    }

    if (input.key === "BrowserBack") {
      event.preventDefault();
      navigateGuestBack();
      return;
    }
    if (input.key === "BrowserForward") {
      event.preventDefault();
      navigateGuestForward();
      return;
    }

    // Unconditional history shortcuts that never conflict with text input cursor movement.
    if (isMac && input.meta && !input.control && !input.alt && !input.shift) {
      if (input.key === "[") {
        event.preventDefault();
        navigateGuestBack();
        return;
      }
      if (input.key === "]") {
        event.preventDefault();
        navigateGuestForward();
        return;
      }
    }

    if (!isMac && input.alt && !input.control && !input.meta && !input.shift) {
      if (input.key === "ArrowLeft") {
        event.preventDefault();
        navigateGuestBack();
        return;
      }
      if (input.key === "ArrowRight") {
        event.preventDefault();
        navigateGuestForward();
        return;
      }
    }

    // On macOS, Cmd+Left/Right and Option+Left/Right move the cursor inside text inputs,
    // so only treat them as history navigation when no editable element is focused.
    if (
      isMac &&
      !input.control &&
      !input.shift &&
      ((input.meta && !input.alt) || (input.alt && !input.meta)) &&
      (input.key === "ArrowLeft" || input.key === "ArrowRight")
    ) {
      const direction = input.key === "ArrowLeft" ? "back" : "forward";
      void contents
        .executeJavaScript(editableCheckJs, true)
        .then(shouldSkip => {
          if (shouldSkip) {
            return;
          }
          if (direction === "back") {
            navigateGuestBack();
          } else {
            navigateGuestForward();
          }
        })
        .catch(() => {
          // Ignore if contents closed mid-check.
        });
    }
  });
}

function attachWindowNavigationGestures(win) {
  win.on("swipe", (_event, direction) => {
    if (direction === "left") {
      navigateGuestBack();
    } else if (direction === "right") {
      navigateGuestForward();
    }
  });
  win.on("app-command", (_event, command) => {
    if (command === "browser-backward") {
      navigateGuestBack();
    } else if (command === "browser-forward") {
      navigateGuestForward();
    }
  });
}

function installAppMenu() {
  const isMac = process.platform === "darwin";
  const template = [
    ...(isMac ? [{role: "appMenu"}] : []),
    {role: "fileMenu"},
    {role: "editMenu"},
    {
      label: "History",
      submenu: [
        {
          id: "nav-back",
          label: "Back",
          accelerator: isMac ? "Command+[" : "Alt+Left",
          enabled: false,
          click: () => navigateGuestBack(),
        },
        {
          id: "nav-forward",
          label: "Forward",
          accelerator: isMac ? "Command+]" : "Alt+Right",
          enabled: false,
          click: () => navigateGuestForward(),
        },
      ],
    },
    {
      label: "View",
      submenu: [
        {
          label: "Reload Preview",
          accelerator: "CmdOrCtrl+R",
          click: () => reloadGuest(),
        },
        {type: "separator"},
        {role: "resetZoom"},
        {role: "zoomIn"},
        {role: "zoomOut"},
        {type: "separator"},
        {role: "togglefullscreen"},
      ],
    },
    {role: "windowMenu"},
  ];
  appMenu = Menu.buildFromTemplate(template);
  Menu.setApplicationMenu(appMenu);
  syncMenuNavState(getNavigationState());
}

// Enforce strict security on any embedded webview guest contents.
app.on("web-contents-created", (_event, contents) => {
  if (contents.getType() !== "webview") {
    return;
  }
  guestWebContentsId = contents.id;
  const expectedOrigin = new URL(previewUrl).origin;
  if (isPage) {
    contents.session.setPermissionRequestHandler(
      (_contents, _permission, callback) => callback(false)
    );
    contents.session.setPermissionCheckHandler(() => false);
  }

  attachNavigationShortcuts(contents, {skipWhenWebviewFocused: false});

  const syncNav = () => pushNavState(contents);
  contents.on("did-navigate", syncNav);
  contents.on("did-navigate-in-page", syncNav);
  contents.on("did-finish-load", syncNav);
  contents.on("did-stop-loading", syncNav);
  contents.on("dom-ready", syncNav);
  contents.on("destroyed", () => {
    if (guestWebContentsId === contents.id) {
      guestWebContentsId = null;
      pushNavState(null);
    }
  });
  pushNavState(contents);

  if (isPage) {
    contents.on("will-redirect", (event, url, _inPlace, isMainFrame) => {
      if (isMainFrame && URL.parse(url)?.origin !== expectedOrigin) {
        event.preventDefault();
      }
    });
  }

  contents.on("will-navigate", (navEvent, targetUrl) => {
    try {
      const parsed = new URL(targetUrl);
      if (parsed.origin === expectedOrigin) {
        return;
      }
      navEvent.preventDefault();
      if (!isPage && parsed.protocol === "https:") {
        void shell.openExternal(parsed.href);
      }
    } catch {
      navEvent.preventDefault();
    }
  });

  contents.setWindowOpenHandler(({url: targetUrl}) => {
    try {
      const parsed = new URL(targetUrl);
      if (!isPage && parsed.protocol === "https:") {
        void shell.openExternal(parsed.href);
      }
    } catch {
      // Ignore invalid URLs.
    }
    return {action: "deny"};
  });
});

ipcMain.handle("preview:get-config", () => ({
  taskId,
  title,
  branch: targetLabel,
  route: opts.route,
  isPage,
  url: previewUrl,
  theme: nativeTheme.themeSource,
  platform: process.platform,
  navState: getNavigationState(),
}));

ipcMain.handle("preview:get-nav-state", () => getNavigationState());

ipcMain.handle("preview:go-back", () => {
  const ok = navigateGuestBack();
  return {ok, ...getNavigationState()};
});

ipcMain.handle("preview:go-forward", () => {
  const ok = navigateGuestForward();
  return {ok, ...getNavigationState()};
});

ipcMain.handle("preview:get-thread", () => readCurrentThread());

ipcMain.handle("preview:send-reply", async (_event, text) =>
  sendOwnerReply(text)
);

ipcMain.handle("preview:set-theme", (_event, source) => {
  if (source === "system" || source === "light" || source === "dark") {
    nativeTheme.themeSource = source;
  }
  return nativeTheme.themeSource;
});

ipcMain.handle("preview:toggle-devtools", (_event, id) => {
  if (typeof id !== "number" || id !== guestWebContentsId) {
    return false;
  }
  const target = webContents.fromId(id);
  if (!target || target.isDestroyed()) {
    return false;
  }
  if (target.isDevToolsOpened()) {
    target.closeDevTools();
  } else {
    target.openDevTools({mode: "detach"});
  }
  return true;
});

async function boot() {
  putStatus("starting", {pid: process.pid});

  const page = isPage ? readPageTarget(tasksDir, taskId) : undefined;
  if (page && page.pageKey !== opts.pageKey) {
    throw new Error("Page target changed while opening.");
  }
  if (page?.url) {
    previewUrl = page.url;
  } else {
    vitePort = await allocateFreePort();
    previewUrl = buildLocalPreviewUrl(
      vitePort,
      page?.devServer.route ?? opts.route
    );
    const runner = startViteRunner(
      vitePort,
      page?.devServer.cwd ?? join(opts.worktree, "web")
    );
    await waitForViteReady(runner, previewUrl);
  }

  installAppMenu();
  startTaskWatching();

  mainWindow = new BrowserWindow({
    width: 1440,
    height: 900,
    minWidth: 800,
    minHeight: 560,
    show: false,
    title: `${taskId} — ${title} (${targetLabel})`,
    webPreferences: {
      preload: join(here, "preload.cjs"),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      webviewTag: true,
    },
  });
  attachNavigationShortcuts(mainWindow.webContents, {
    skipWhenWebviewFocused: true,
  });
  attachWindowNavigationGestures(mainWindow);

  mainWindow.webContents.on(
    "will-attach-webview",
    (event, webPreferences, params) => {
      delete webPreferences.preload;
      webPreferences.nodeIntegration = false;
      webPreferences.contextIsolation = true;
      webPreferences.sandbox = true;

      const expectedOrigin = new URL(previewUrl).origin;
      try {
        const parsed = new URL(params.src || "");
        if (parsed.origin !== expectedOrigin) {
          event.preventDefault();
        }
      } catch {
        event.preventDefault();
      }
    }
  );

  // Read-only checks for page previews and smoke tests. No clicks, keystrokes or window activation.
  if (opts.headlessTest && (isPage || opts.smoke)) {
    await mainWindow.loadFile(join(here, "shell.html"));
    const deadline = Date.now() + 15000;
    while (Date.now() < deadline) {
      const guest = getGuestWebContents();
      if (guest && guest.getURL() === previewUrl && !guest.isLoading()) {
        const checks = {
          guestHasRequire: await guest.executeJavaScript(
            "typeof window.require !== 'undefined'"
          ),
          threadItems: await mainWindow.webContents.executeJavaScript(
            `document.querySelectorAll('#thread-list [role="listitem"]').length`
          ),
        };
        process.stdout.write(
          `${JSON.stringify({event: "headless-ready", pid: process.pid, vitePgid, port: vitePort, checks})}\n`
        );
        putStatus("open", {pid: process.pid, port: vitePort});
        if (opts.headlessHoldMs > 0) {
          setTimeout(() => mainWindow.close(), opts.headlessHoldMs);
        }
        return;
      }
      await sleep(50);
    }
    throw new Error("Timed out waiting for preview guest.");
  }

  if (opts.headlessTest) {
    await mainWindow.loadFile(join(here, "shell.html"));
    const checks = await mainWindow.webContents.executeJavaScript(
      `(async () => {
      const delay = ms => new Promise(resolve => { setTimeout(resolve, ms); });
      const wv = document.getElementById("preview-webview");
      const waitDomReady = () => new Promise((resolve, reject) => {
        const t = setTimeout(() => reject(new Error("webview dom-ready timeout")), 15000);
        const done = () => { clearTimeout(t); resolve(); };
        try {
          if (wv && typeof wv.getURL === "function" && wv.getURL().startsWith("http://127.0.0.1:")) {
            done();
            return;
          }
        } catch {
          // WebView not attached yet; wait for dom-ready below.
        }
        wv.addEventListener("dom-ready", done, { once: true });
      });
      await waitDomReady();

      const hasNodeRequire = typeof window.require !== "undefined";
      const guestHasRequire = await wv.executeJavaScript("typeof window.require !== 'undefined'");

      // Viewport presets
      const stage = document.getElementById("preview-stage");
      document.querySelector('[data-viewport="desktop"]').click();
      const desktopMode = stage.getAttribute("data-viewport");
      document.querySelector('[data-viewport="mobile"]').click();
      const mobileMode = stage.getAttribute("data-viewport");
      document.querySelector('[data-viewport="full"]').click();
      const fullMode = stage.getAttribute("data-viewport");

      // Theme switching via nativeTheme.themeSource -> prefers-color-scheme in webview
      document.querySelector('[data-theme="dark"]').click();
      await delay(150);
      const darkMatches = await wv.executeJavaScript("window.matchMedia('(prefers-color-scheme: dark)').matches");
      document.querySelector('[data-theme="light"]').click();
      await delay(150);
      const lightMatches = await wv.executeJavaScript("window.matchMedia('(prefers-color-scheme: light)').matches");
      document.querySelector('[data-theme="system"]').click();

      // Thread entries rendered
      const threadItems = document.querySelectorAll('#thread-list [role="listitem"]').length;

      // Back / Forward navigation controls (SPA pushState + button click + full navigation)
      const btnBack = document.getElementById("btn-back");
      const btnForward = document.getElementById("btn-forward");
      const metaRoute = document.getElementById("meta-route");

      const waitCond = async (fn, label, timeoutMs = 10000) => {
        const deadline = Date.now() + timeoutMs;
        while (Date.now() < deadline) {
          if (fn()) return;
          await delay(40);
        }
        throw new Error("Timed out waiting for " + label + " (route=" + metaRoute.textContent + ", backDisabled=" + btnBack.disabled + ", fwdDisabled=" + btnForward.disabled + ")");
      };

      await waitCond(() => metaRoute.textContent === "/" && btnBack.disabled && btnForward.disabled, "initial nav state");
      const navInitial = {
        route: metaRoute.textContent,
        backDisabled: btnBack.disabled,
        forwardDisabled: btnForward.disabled,
      };

      // Real TanStack Router SPA navigation (/ -> /guide) via clicking the guide link
      await wv.executeJavaScript(
        "(() => { const a = Array.from(document.querySelectorAll('a')).find((el) => el.getAttribute('href') === '/guide'); if (!a) throw new Error('missing /guide link'); a.click(); })()",
        true,
      );
      await waitCond(() => metaRoute.textContent === "/guide" && !btnBack.disabled && btnForward.disabled, "after SPA link click");
      const navAfterSpa = {
        route: metaRoute.textContent,
        backDisabled: btnBack.disabled,
        forwardDisabled: btnForward.disabled,
      };

      // Click Back toolbar button (/guide -> /)
      btnBack.click();
      await waitCond(() => metaRoute.textContent === "/" && btnBack.disabled && !btnForward.disabled, "after Back button");
      const navAfterBackBtn = {
        route: metaRoute.textContent,
        backDisabled: btnBack.disabled,
        forwardDisabled: btnForward.disabled,
      };

      // Click Forward toolbar button (/ -> /guide)
      btnForward.click();
      await waitCond(() => metaRoute.textContent === "/guide" && !btnBack.disabled && btnForward.disabled, "after Forward button");
      const navAfterForwardBtn = {
        route: metaRoute.textContent,
        backDisabled: btnBack.disabled,
        forwardDisabled: btnForward.disabled,
      };

      // Full document navigation (/guide -> /help)
      await wv.executeJavaScript('window.location.assign("/help");', true);
      await waitCond(() => metaRoute.textContent === "/help" && !btnBack.disabled && btnForward.disabled, "after full navigation");
      const navAfterFull = {
        route: metaRoute.textContent,
        backDisabled: btnBack.disabled,
        forwardDisabled: btnForward.disabled,
      };

      return {
        title: document.title,
        hasNodeRequire,
        guestHasRequire,
        desktopMode,
        mobileMode,
        fullMode,
        darkMatches,
        lightMatches,
        threadItems,
        navInitial,
        navAfterSpa,
        navAfterBackBtn,
        navAfterForwardBtn,
        navAfterFull,
      };
    })()`,
      true
    );

    // Keyboard shortcut verification via real Electron before-input-event on guest & shell.
    const guest = getGuestWebContents();
    const waitShellNav = async (
      expectedRoute,
      expectBack,
      expectForward,
      label
    ) => {
      const deadline = Date.now() + 10_000;
      while (Date.now() < deadline) {
        const snap = await mainWindow.webContents.executeJavaScript(
          `({
          route: document.getElementById("meta-route").textContent,
          backDisabled: document.getElementById("btn-back").disabled,
          forwardDisabled: document.getElementById("btn-forward").disabled,
        })`,
          true
        );
        if (
          snap.route === expectedRoute &&
          snap.backDisabled === !expectBack &&
          snap.forwardDisabled === !expectForward
        ) {
          return snap;
        }
        await sleep(40);
      }
      throw new Error(`Timed out waiting for ${label}`);
    };

    const isMac = process.platform === "darwin";
    // Send Back shortcut directly to embedded guest webContents
    guest.sendInputEvent({
      type: "keyDown",
      keyCode: isMac ? "[" : "Left",
      modifiers: [isMac ? "meta" : "alt"],
    });
    const navAfterShortcutBack = await waitShellNav(
      "/guide",
      true,
      true,
      "shortcut Back"
    );

    // Send Forward shortcut directly to embedded guest webContents
    guest.sendInputEvent({
      type: "keyDown",
      keyCode: isMac ? "]" : "Right",
      modifiers: [isMac ? "meta" : "alt"],
    });
    const navAfterShortcutForward = await waitShellNav(
      "/help",
      true,
      false,
      "shortcut Forward"
    );

    // Focus the shell's #thread-input textarea and verify Cmd+Left / Alt+Left do NOT navigate away.
    await mainWindow.webContents.executeJavaScript(
      `(() => {
      const ta = document.getElementById("thread-input");
      ta.value = "hello world";
      ta.focus();
      ta.setSelectionRange(ta.value.length, ta.value.length);
    })()`,
      true
    );
    if (isMac) {
      mainWindow.webContents.sendInputEvent({
        type: "keyDown",
        keyCode: "Left",
        modifiers: ["meta"],
      });
      mainWindow.webContents.sendInputEvent({
        type: "keyDown",
        keyCode: "Left",
        modifiers: ["alt"],
      });
      await sleep(180);
    }
    const navAfterEditableArrow =
      await mainWindow.webContents.executeJavaScript(
        `({
      route: document.getElementById("meta-route").textContent,
      backDisabled: document.getElementById("btn-back").disabled,
      forwardDisabled: document.getElementById("btn-forward").disabled,
    })`,
        true
      );

    checks.navAfterShortcutBack = navAfterShortcutBack;
    checks.navAfterShortcutForward = navAfterShortcutForward;
    checks.navAfterEditableArrow = navAfterEditableArrow;

    putStatus("open", {pid: process.pid, port: vitePort});
    process.stdout.write(
      `${JSON.stringify({
        event: "headless-ready",
        pid: process.pid,
        vitePgid,
        port: vitePort,
        url: previewUrl,
        userData: app.getPath("userData"),
        checks,
      })}\n`
    );
    if (opts.headlessHoldMs > 0) {
      setTimeout(() => void shutdownAndExit(0), opts.headlessHoldMs);
    }
    return;
  }

  let markedOpen = false;
  const markOpenOnce = () => {
    if (markedOpen) {
      return;
    }
    markedOpen = true;
    putStatus("open", {pid: process.pid, port: vitePort});
  };

  mainWindow.once("ready-to-show", () => {
    if (!mainWindow || mainWindow.isDestroyed()) {
      return;
    }
    if (opts.background) {
      mainWindow.showInactive();
    } else {
      mainWindow.show();
    }
    markOpenOnce();
  });

  mainWindow.on("closed", () => {
    mainWindow = null;
  });

  await mainWindow.loadFile(join(here, "shell.html"));
  if (!mainWindow.isVisible() && !opts.background) {
    mainWindow.show();
  }
  markOpenOnce();
}

app
  .whenReady()
  .then(boot)
  .catch(async err => {
    const reason = isPage
      ? "Could not start the page preview. Check its local target and dependencies."
      : err instanceof Error
        ? err.message
        : String(err);
    putStatus("failed", {reason});
    await stopViteCleanly();
    app.exit(1);
  });
