// Dev launcher: runs the app inside this Node process through Vite's module runner, with HMR
// and React Fast Refresh. No browser is involved: Vite transforms TS/TSX with Oxc (including
// the Fast Refresh transform) and pushes updates to the in-process runner.
//
//   node tools/dev.mjs app/main.tsx
//
// Prints one JSON line per hot update with the time from the file's save (its mtime) to the
// first painted frame containing the update.
import { createServer, createServerModuleRunner, transformWithOxc } from "vite";
import { statSync } from "node:fs";
import { resolve } from "node:path";
import RefreshRuntime from "react-refresh/runtime";

// Fast Refresh must hook into React before any renderer loads.
RefreshRuntime.injectIntoGlobalHook(globalThis);
globalThis.__RefreshRuntime = RefreshRuntime;

const root = resolve(import.meta.dirname, "..");
const entry = process.argv[2] ?? "app/main.tsx";

let pendingSave = null; // { file, mtime, t }
let refreshTimer = null;
globalThis.__scheduleRefresh = () => {
  if (process.env.REACT_BLITZ_DEBUG) console.log("[hmr] accepted", Date.now());
  clearTimeout(refreshTimer);
  refreshTimer = setTimeout(async () => {
    const { onCommit, onFrame } = await runner.import("/src/renderer/index.ts");
    const save = pendingSave;
    let target = Infinity;
    const offC = onCommit((s) => {
      if (target === Infinity) target = s;
    });
    const offF = onFrame((f) => {
      if (f.seq < target) return;
      offC();
      offF();
      if (save) {
        console.log(
          JSON.stringify({ event: "hmr", file: save.file, saveToFrameMs: Math.round(f.at - save.mtime), notifyToFrameMs: Math.round(f.at - save.t) }),
        );
      }
    });
    const result = RefreshRuntime.performReactRefresh();
    if (process.env.REACT_BLITZ_DEBUG) {
      const hook = globalThis.__REACT_DEVTOOLS_GLOBAL_HOOK__;
      console.log("[hmr] refresh", JSON.stringify({
        updated: result?.updatedFamilies?.size, stale: result?.staleFamilies?.size,
        renderers: hook?.renderers?.size, unrecoverable: RefreshRuntime.hasUnrecoverableErrors(),
      }));
    }
  }, 0);
};

/** Compile app components with the Fast Refresh transform and add an HMR accept boundary.
 *  Vite's own Oxc plugin turns `jsx.refresh` off for any environment whose consumer is
 *  "server", which includes the module runner's environment, so we run the transform here,
 *  before Vite's plugin sees the file (it then finds plain JS and leaves it alone). */
const REFRESH_JSX = { runtime: "automatic", development: true, refresh: { refreshReg: "__rr_reg", refreshSig: "__rr_sig" } };
function reactRefreshForRunner() {
  return {
    name: "react-refresh-for-runner",
    enforce: "pre",
    async transform(source, id) {
      if (!/\/app\/.*\.tsx$/.test(id) || id.endsWith("/main.tsx")) return null;
      const { code: compiled, map } = await transformWithOxc(source, id, { jsx: REFRESH_JSX, sourcemap: true });
      const code = compiled;
      const footer = `
function __rr_reg(type, id) { globalThis.__RefreshRuntime.register(type, ${JSON.stringify(id)} + " " + id); }
function __rr_sig() { return globalThis.__RefreshRuntime.createSignatureFunctionForTransform(); }
if (import.meta.hot) { import.meta.hot.accept(() => globalThis.__scheduleRefresh()); }
`;
      return { code: code + footer, map }; // the footer is appended, so the map stays valid
    },
  };
}

const server = await createServer({
  root,
  configFile: false,
  appType: "custom",
  logLevel: "warn",
  // `ws: false` drops the browser WebSocket only. Do not set `hmr: false`: Vite then skips
  // handleHMRUpdate for every environment, including the in-process module runner.
  server: { middlewareMode: true, ws: false, watch: { usePolling: false } },
  oxc: { jsx: { runtime: "automatic", development: true } }, // for files outside app/
  plugins: [reactRefreshForRunner()],
  ssr: { external: ["react", "react-reconciler", "react-refresh"] },
});

const debug = process.env.REACT_BLITZ_DEBUG ? (...a) => console.log("[hmr]", ...a) : () => {};
server.watcher.on("change", (file) => {
  debug("change", file, Date.now());
  try {
    pendingSave = { file: file.replace(root + "/", ""), mtime: statSync(file).mtimeMs, t: Date.now() };
  } catch {}
});

const runner = createServerModuleRunner(server.environments.ssr, { hmr: { logger: false } });
await runner.import("/" + entry);
