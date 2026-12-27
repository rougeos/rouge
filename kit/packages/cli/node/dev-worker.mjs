// Dev mode, in the app's worker thread: runs the app through Vite's module runner with React
// Fast Refresh and the class compiler. No browser and no dev server port: Vite transforms
// modules in this process and pushes hot updates to the in-process runner. Prints one JSON line
// per hot update with the time from the file's save (its mtime) to the frame containing the
// update being presented.
import { workerData } from "node:worker_threads";
import { statSync, writeSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import RefreshRuntime from "react-refresh/runtime";
import { failStart } from "./start-failure.mjs";

// There before the app's modules load, which may ask it which key is Command (platform.ts, loadHost).
globalThis.__kitHost = createRequire(import.meta.url)(process.env.KIT_ADDON);

const out = (o) => writeSync(2, JSON.stringify(o) + "\n");
for (const k of ["log", "info", "warn", "error", "debug"]) console[k] = (...a) => writeSync(2, a.map((x) => (typeof x === "string" ? x : x instanceof Error ? x.stack : JSON.stringify(x))).join(" ") + "\n");

// Dev mode keeps the app running through an error nothing caught (a throw in a timer, a promise
// nobody awaited), as a browser page does: the error goes to the log as {"event":"app-error"}
// and the window goes on answering. Without this, one such error in an entry or a component
// being edited ends the app's thread while its window stays open (T062). A built app ends on
// one instead, and its window shows it (docs/threads.md, "Busy state"). Once the renderer is
// loaded it writes these lines itself (packages/react/src/reconciler.ts).
const appError = (origin) => (e) => {
  if (!globalThis.__kitReportsAppErrors || origin === "unhandledRejection") out({ event: "app-error", origin, error: String(e?.stack ?? e) });
};
process.on("uncaughtException", appError("uncaughtException"));
process.on("unhandledRejection", appError("unhandledRejection"));

RefreshRuntime.injectIntoGlobalHook(globalThis);
// The renderer mounts the app again when the host reports a node it does not hold (reconciler.ts,
// "out of step"); a built app only logs it.
globalThis.__kitDevMode = true;
globalThis.__RefreshRuntime = RefreshRuntime;

const { createServer, createServerModuleRunner, transformWithOxc } = await import("vite");
const { styleCompiler } = await import("@rouge-kit/style/plugins");

// The framework's folder (kit/), so its apps and packages are under Vite's root. An app outside
// it (an app of the repository's apps/) is loaded through Vite's /@fs/, and its folder watched.
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const entry = workerData.entry;
const appDir = dirname(entry);
const isOutside = !entry.startsWith(root + "/");
const JSX_SOURCE = "@rouge-kit/react";
// Options for hosts built on dev mode (the canvas, kit/packages/canvas):
// - refreshDirs: folders whose .tsx modules get React Fast Refresh (default: the app's folder);
// - bubble: a RegExp source; matching modules do not accept their own updates, so an update
//   reaches the module that imports them (the canvas's list of entries);
// - plugins: a module whose default export returns more Vite plugins, given workerData;
// - watch: more folders to watch (folders outside the workspace, or under crates/, which is not).
const refreshDirs = (workerData.refreshDirs ?? [appDir]).map((d) => resolve(d) + "/");
const bubble = workerData.bubble ? new RegExp(workerData.bubble) : null;
const watchDirs = (workerData.watch ?? []).map((d) => resolve(d));
const inIgnoredCrates = (p) => p.includes("/crates/") && !watchDirs.some((d) => p === d || p.startsWith(d + "/") || d.startsWith(p + "/"));
const extraPlugins = workerData.plugins ? await (await import(workerData.plugins)).default(workerData) : [];

let pendingSave = null;
const savedFiles = new Set();
const STALE_SAVE_MS = 60000;
let timer = null;
let runner;
let kit = null; // the renderer module the app runs on (loaded with the app)

// Times the save: the next commit carries it. Armed when the update is about to be committed,
// not later: a host that reloads modules itself (the canvas, for entry files) commits before
// the refresh below runs, and arming after that commit timed whatever commit came next.
function armSaveTiming() {
  const save = pendingSave;
  if (!save || !kit) return;
  pendingSave = null;
  // A save this long before any update did not cause it: an update that came of it would have
  // come within seconds (a stylesheet that recompiles every module takes about 15 s).
  if (Date.now() - save.t > STALE_SAVE_MS) {
    savedFiles.clear();
    return;
  }
  // A save that changes nothing on screen (an entry the canvas does not show) commits nothing:
  // it is reported as such rather than timed against some later, unrelated commit.
  const commits = kit.stats.commits;
  let done = false;
  // Every file saved since the last update (a save of several files lands as one update).
  const files = [...savedFiles];
  savedFiles.clear();
  kit.notifyOnNextCommit().then(({ ms }) => {
    if (done) return;
    done = true;
    const line = { event: "hmr", file: save.file, saveToFrameMs: Math.round(ms - save.mtime), notifyToFrameMs: Math.round(ms - save.t) };
    out(line);
    globalThis.__kitHotApplied?.({ ...line, files });
  });
  setTimeout(() => {
    if (done || kit.stats.commits !== commits) return;
    done = true;
    const line = { event: "hmr", file: save.file, saveToFrameMs: null, unchanged: true };
    out(line);
    globalThis.__kitHotApplied?.({ ...line, files });
  }, 50);
}

globalThis.__scheduleRefresh = () => {
  armSaveTiming();
  clearTimeout(timer);
  timer = setTimeout(async () => {
    // The renderer as now loaded: a program reload loads it again (reconciler.ts, "the thread's
    // window"), and the earlier load no longer holds the window.
    kit = await runner.import(JSX_SOURCE);
    armSaveTiming();
    const t = Date.now();
    // A hot reload lands at once: a remounted component must not replay its entrance.
    // If an error had taken the app's tree down, or this reload does, the app is mounted again after
    // it (reconciler.ts, "an error nothing caught").
    const reloaded = globalThis.__kitWindow?.mounted?.reloading?.();
    const r = kit.instantly(() => RefreshRuntime.performReactRefresh());
    reloaded?.();
    out({ event: "refresh", updated: r?.updatedFamilies?.size ?? 0, stale: r?.staleFamilies?.size ?? 0, ms: Date.now() - t });
    // For a host that waits for an update to reach the components (the canvas's control API).
    globalThis.__kitRefreshed?.({ at: t, updated: r?.updatedFamilies?.size ?? 0 });
  }, 0);
};

const REFRESH_JSX = { runtime: "automatic", importSource: JSX_SOURCE, development: true, refresh: { refreshReg: "__kit_reg", refreshSig: "__kit_sig" } };
function reactRefreshForRunner() {
  return {
    name: "react-refresh-for-runner",
    enforce: "pre",
    async transform(code, id) {
      // The app's own components, not its entry module (which renders once), and its hooks in plain
      // TypeScript (an app's controllers, useName.ts): React is told each hook's own hooks, so a
      // component whose hook calls others now starts anew. Untold, it kept its state under the new
      // code, threw, and the window went blank (T823). Such a file does not take its own update:
      // the components that import it do.
      const isHook = id.endsWith(".ts") && !id.endsWith(".d.ts") && /\buse[A-Z]/.test(code);
      if (!refreshDirs.some((d) => id.startsWith(d)) || id.includes("/node_modules/") || !(id.endsWith(".tsx") || isHook) || id === entry) return null;
      const r = await transformWithOxc(code, id, { jsx: REFRESH_JSX, sourcemap: true });
      const accept = isHook || bubble?.test(id) ? "" : `if (import.meta.hot) { import.meta.hot.accept(() => globalThis.__scheduleRefresh()); }`;
      const footer = `
function __kit_reg(type, id) { globalThis.__RefreshRuntime.register(type, ${JSON.stringify(id)} + " " + id); }
function __kit_sig() { return globalThis.__RefreshRuntime.createSignatureFunctionForTransform(); }
${accept}
`;
      return { code: r.code + footer, map: r.map };
    },
  };
}

const server = await createServer({
  root,
  configFile: false,
  appType: "custom",
  logLevel: "warn",
  // The root is the workspace, so watch only sources: not the Rust build output or test state.
  // Under crates/, only the folders a host asks to watch (the canvas: the Rust code examples its
  // pages read as text, T196), and the folders on the way to them.
  server: { middlewareMode: true, ws: false, watch: { ignored: ["**/target/**", "**/tests/**", "**/dist/**", inIgnoredCrates] } },
  oxc: { jsx: { runtime: "automatic", importSource: JSX_SOURCE, development: true } },
  plugins: [...extraPlugins, styleCompiler({ css: workerData.css }), reactRefreshForRunner()],
  ssr: { external: ["react", "react-reconciler", "react-refresh", "clsx"], noExternal: [/^@rouge-kit\//] },
});
for (const d of [...(workerData.watch ?? []), ...(isOutside ? [appDir] : [])]) server.watcher.add(resolve(d));
// A file replaced by a rename (as editors and file copiers save) can arrive as `add`.
// Only saves that can update the app are timed: a module the app has loaded, a stylesheet (the
// style compiler reads them), or a new file the host picks up itself (`bubble`: the canvas's
// entry files). Any other file under the root (a test, a script, a document) changes nothing on
// screen; timing it once made the next, unrelated update report it, minutes late (T062).
const graph = () => server.environments.ssr.moduleGraph;
const canUpdate = (file, added) =>
  (graph().getModulesByFile(file)?.size ?? 0) > 0 || file.endsWith(".css") || (added && !!bubble?.test(file));
const saved = (file, added = false) => {
  if (!canUpdate(file, added)) return;
  try {
    pendingSave = { file: file.replace(root + "/", ""), mtime: statSync(file).mtimeMs, t: Date.now() };
    savedFiles.add(pendingSave.file);
  } catch {}
};
server.watcher.on("change", (f) => saved(f));
server.watcher.on("add", (f) => saved(f, true));
// The module runner's own lines: a program reload (an update that no module accepts loads every
// module again, the entry's and the renderer's too) is logged, and so is an update that failed;
// the rest of its chatter only with KIT_DEV_HMR_LOG=1.
const hmrLogger = {
  debug: (m) => {
    const s = String(m);
    if (s === "program reload") out({ event: "program-reload" });
    else if (process.env.KIT_DEV_HMR_LOG) out({ event: "hmr-debug", message: s });
  },
  error: (m) => out({ event: "hmr-error", error: String(m?.stack ?? m) }),
};
runner = createServerModuleRunner(server.environments.ssr, { hmr: { logger: hmrLogger } });
out({ event: "dev-ready", ms: Date.now() - workerData.launchedAt });
// Loaded first: an entry module may not finish loading while the app runs (the canvas's does
// not), and the save timing needs it from the first reload.
// An entry that fails while loading ends the start (start-failure.mjs, T384): with nothing loaded
// there is no app for a save to update, and the window would stay blank.
try {
  kit = await runner.import(JSX_SOURCE);
  await runner.import(isOutside ? "/@fs" + entry : "/" + entry.replace(root + "/", ""));
} catch (e) {
  failStart(createRequire(import.meta.url)(process.env.KIT_ADDON), "dev", `the app's entry ${entry} failed to load`, e);
}
