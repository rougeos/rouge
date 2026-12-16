// The React layer's dev/dev-worker.mjs with the styled-component step (tiwi-rune) added before the Tailwind step.
// Dev mode, in the worker thread: runs the app through Vite's module runner with React Fast
// Refresh and the Tailwind compile step. No browser and no dev server port: Vite transforms
// modules in this process and pushes hot updates to the in-process runner (after the earlier
// React proof's tools/dev.mjs). Prints one JSON line per hot update with the time from the file's
// save (its mtime) to the frame containing the update being presented by Rune.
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
const { tailwindRune } = await import("tailwind-rune/plugins");
const { tiwiRune } = await import("tiwi-rune/plugins");

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const entry = workerData.entry;

let pendingSave = null;
let timer = null;
globalThis.__scheduleRefresh = () => {
  clearTimeout(timer);
  timer = setTimeout(async () => {
    const { notifyOnNextCommit } = await runner.import("/packages/rune-react/src/index.ts");
    const save = pendingSave;
    const t = Date.now();
    notifyOnNextCommit().then(({ ms }) => {
      if (save) out({ event: "hmr", file: save.file, saveToFrameMs: Math.round(ms - save.mtime), notifyToFrameMs: Math.round(ms - save.t) });
    });
    const r = RefreshRuntime.performReactRefresh();
    out({ event: "refresh", updated: r?.updatedFamilies?.size ?? 0, stale: r?.staleFamilies?.size ?? 0, ms: Date.now() - t });
  }, 0);
};

const REFRESH_JSX = { runtime: "automatic", importSource: "rune-react", development: true, refresh: { refreshReg: "__rr_reg", refreshSig: "__rr_sig" } };
function reactRefreshForRunner() {
  return {
    name: "react-refresh-for-runner",
    enforce: "pre",
    async transform(code, id) {
      if (!/\/app\/src\/.*\.tsx$/.test(id) || id.endsWith("/main.tsx")) return null;
      const r = await transformWithOxc(code, id, { jsx: REFRESH_JSX, sourcemap: true });
      const footer = `
function __rr_reg(type, id) { globalThis.__RefreshRuntime.register(type, ${JSON.stringify(id)} + " " + id); }
function __rr_sig() { return globalThis.__RefreshRuntime.createSignatureFunctionForTransform(); }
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
  server: { middlewareMode: true, ws: false },
  oxc: { jsx: { runtime: "automatic", importSource: "rune-react", development: true } },
  plugins: [
    tiwiRune({ css: resolve(root, "app/src/app.css") }),
    tailwindRune({ css: resolve(root, "app/src/app.css") }),
    // Optional React Compiler pass (opt/renderers, optimisation round step 3): RR_REACT_COMPILER=1.
    ...(process.env.RR_REACT_COMPILER ? [(await import("../opt/renderers/vite-react-compiler.mjs")).reactCompiler()] : []),
    reactRefreshForRunner(),
  ],
  ssr: { external: ["react", "react-reconciler", "react-refresh", "clsx"], noExternal: ["rune-react", "tailwind-rune", "live-query", "tiwi-rune"] },
});
server.watcher.on("change", (file) => {
  try { pendingSave = { file: file.replace(root + "/", ""), mtime: statSync(file).mtimeMs, t: Date.now() }; } catch {}
});
const runner = createServerModuleRunner(server.environments.ssr, { hmr: { logger: false } });
out({ event: "dev-ready", ms: Date.now() - workerData.launchedAt });
await runner.import("/" + entry.replace(root + "/", ""));
