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

RefreshRuntime.injectIntoGlobalHook(globalThis);
globalThis.__RefreshRuntime = RefreshRuntime;

const { createServer, createServerModuleRunner, transformWithOxc } = await import("vite");
const { styleCompiler } = await import("@rouge-kit/style/plugins");

// The workspace root (kit/), so the app and the packages are both under Vite's root.
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const entry = workerData.entry;
const appDir = dirname(entry);
const JSX_SOURCE = "@rouge-kit/react";

let pendingSave = null;
let timer = null;
let runner;
globalThis.__scheduleRefresh = () => {
  clearTimeout(timer);
  timer = setTimeout(async () => {
    const { notifyOnNextCommit } = await runner.import(JSX_SOURCE);
    const save = pendingSave;
    const t = Date.now();
    notifyOnNextCommit().then(({ ms }) => {
      if (save) out({ event: "hmr", file: save.file, saveToFrameMs: Math.round(ms - save.mtime), notifyToFrameMs: Math.round(ms - save.t) });
    });
    const r = RefreshRuntime.performReactRefresh();
    out({ event: "refresh", updated: r?.updatedFamilies?.size ?? 0, stale: r?.staleFamilies?.size ?? 0, ms: Date.now() - t });
  }, 0);
};

const REFRESH_JSX = { runtime: "automatic", importSource: JSX_SOURCE, development: true, refresh: { refreshReg: "__kit_reg", refreshSig: "__kit_sig" } };
function reactRefreshForRunner() {
  return {
    name: "react-refresh-for-runner",
    enforce: "pre",
    async transform(code, id) {
      // The app's own components, not its entry module (which renders once).
      if (!id.startsWith(appDir + "/") || !id.endsWith(".tsx") || id === entry) return null;
      const r = await transformWithOxc(code, id, { jsx: REFRESH_JSX, sourcemap: true });
      const footer = `
function __kit_reg(type, id) { globalThis.__RefreshRuntime.register(type, ${JSON.stringify(id)} + " " + id); }
function __kit_sig() { return globalThis.__RefreshRuntime.createSignatureFunctionForTransform(); }
if (import.meta.hot) { import.meta.hot.accept(() => globalThis.__scheduleRefresh()); }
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
  server: { middlewareMode: true, ws: false, watch: { ignored: ["**/target/**", "**/tests/**", "**/.rune/**", "**/dist/**", "**/crates/**"] } },
  oxc: { jsx: { runtime: "automatic", importSource: JSX_SOURCE, development: true } },
  plugins: [styleCompiler({ css: workerData.css }), reactRefreshForRunner()],
  ssr: { external: ["react", "react-reconciler", "react-refresh", "clsx"], noExternal: [/^@rouge-kit\//] },
});
server.watcher.on("change", (file) => {
  try { pendingSave = { file: file.replace(root + "/", ""), mtime: statSync(file).mtimeMs, t: Date.now() }; } catch {}
});
runner = createServerModuleRunner(server.environments.ssr, { hmr: { logger: false } });
out({ event: "dev-ready", ms: Date.now() - workerData.launchedAt });
await runner.import("/" + entry.replace(root + "/", ""));
