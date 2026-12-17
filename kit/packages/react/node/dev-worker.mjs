// Dev mode, in the app's worker thread: runs the app through Vite's module runner with React
// Fast Refresh and the class compiler. No browser and no dev server port: Vite transforms
// modules in this process and pushes hot updates to the in-process runner. Prints one JSON line
// per hot update with the time from the file's save (its mtime) to the frame containing the
// update being presented.
import { workerData } from "node:worker_threads";
import { statSync, writeSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import RefreshRuntime from "react-refresh/runtime";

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

// Throwaway (T075 (c), kit/t075-dev): React's production build in dev mode. React and the
// reconciler are loaded once here with NODE_ENV=production, so the app's later imports of them
// get these copies from Node's module cache; NODE_ENV is set back, so our own packages and the
// style compiler stay in development.
if (process.env.KIT_REACT_PROD) {
  const { createRequire } = await import("node:module");
  const req = createRequire(import.meta.url);
  const prev = process.env.NODE_ENV;
  process.env.NODE_ENV = "production";
  for (const m of ["react", "react/jsx-runtime", "react/jsx-dev-runtime", "react-reconciler", "react-reconciler/constants", "scheduler"]) req(m);
  if (prev === undefined) delete process.env.NODE_ENV; else process.env.NODE_ENV = prev;
  out({ event: "react-build", production: Object.keys(req.cache).filter((k) => /react(-reconciler)?\.(production|development)\.js$/.test(k)).map((k) => k.split("/").slice(-1)[0]) });
}
RefreshRuntime.injectIntoGlobalHook(globalThis);
globalThis.__RefreshRuntime = RefreshRuntime;

const { createServer, createServerModuleRunner, transformWithOxc } = await import("vite");
const { styleCompiler } = await import("@rouge-kit/style/plugins");

// The workspace root (kit/), so the app and the packages are both under Vite's root.
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const entry = workerData.entry;
const appDir = dirname(entry);
const JSX_SOURCE = "@rouge-kit/react";
// Options for hosts built on dev mode (the canvas, kit/packages/canvas):
// - refreshDirs: folders whose .tsx modules get React Fast Refresh (default: the app's folder);
// - bubble: a RegExp source; matching modules do not accept their own updates, so an update
//   reaches the module that imports them (the canvas's list of entries);
// - plugins: a module whose default export returns more Vite plugins, given workerData;
// - watch: more folders to watch (folders outside the workspace).
const refreshDirs = (workerData.refreshDirs ?? [appDir]).map((d) => resolve(d) + "/");
const bubble = workerData.bubble ? new RegExp(workerData.bubble) : null;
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
    kit ??= await runner.import(JSX_SOURCE);
    armSaveTiming();
    const t = Date.now();
    // A hot reload lands at once: a remounted component must not replay its entrance.
    const r = kit.instantly(() => RefreshRuntime.performReactRefresh());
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
      // The app's own components, not its entry module (which renders once).
      if (!refreshDirs.some((d) => id.startsWith(d)) || id.includes("/node_modules/") || !id.endsWith(".tsx") || id === entry) return null;
      const r = await transformWithOxc(code, id, { jsx: REFRESH_JSX, sourcemap: true });
      const accept = bubble?.test(id) ? "" : `if (import.meta.hot) { import.meta.hot.accept(() => globalThis.__scheduleRefresh()); }`;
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
  server: { middlewareMode: true, ws: false, watch: { ignored: ["**/target/**", "**/tests/**", "**/dist/**", "**/crates/**"] } },
  oxc: { jsx: { runtime: "automatic", importSource: JSX_SOURCE, development: true } },
  plugins: [...extraPlugins, styleCompiler({ css: workerData.css }), reactRefreshForRunner()],
  ssr: { external: ["react", "react-reconciler", "react-refresh", "clsx"], noExternal: [/^@rouge-kit\//] },
});
for (const d of workerData.watch ?? []) server.watcher.add(resolve(d));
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
runner = createServerModuleRunner(server.environments.ssr, { hmr: { logger: false } });
out({ event: "dev-ready", ms: Date.now() - workerData.launchedAt });
// Loaded first: an entry module may not finish loading while the app runs (the canvas's does
// not), and the save timing needs it from the first reload.
kit = await runner.import(JSX_SOURCE);
await runner.import("/" + entry.replace(root + "/", ""));
