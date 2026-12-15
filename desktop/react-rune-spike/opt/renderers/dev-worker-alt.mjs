// Dev mode for the Preact and Solid builds, in the app's worker: dev/dev-worker.mjs's shape (Vite's
// module runner, no browser, no port, the Tailwind transform first), with
//   RR_RENDERER=preact: the proof's app on preact/compat, hot reload by Prefresh
//                       (@prefresh/babel-plugin + @prefresh/core, wired as @prefresh/vite does);
//   RR_RENDERER=solid:  the Solid port, babel-preset-solid (universal) + solid-refresh (bundler "vite").
// Started by opt/renderers/launch-dev.mjs. Prints {"event":"hmr", saveToFrameMs} as the proof's
// worker does: from a file's mtime to Rune presenting the first commit after the change.
import { workerData } from "node:worker_threads";
import { statSync, writeSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const out = (o) => writeSync(2, JSON.stringify(o) + "\n");
for (const k of ["log", "info", "warn", "error", "debug"]) console[k] = (...a) => writeSync(2, a.map((x) => (typeof x === "string" ? x : x instanceof Error ? x.stack : JSON.stringify(x))).join(" ") + "\n");
globalThis.self ??= globalThis; // Prefresh's runtime names the global `self`

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const req = createRequire(resolve(here, "package.json"));
const babel = req("@babel/core");
const renderer = process.env.RR_RENDERER ?? "preact";
const entry = workerData.entry;
const NM = resolve(here, "node_modules");

const { createServer, createServerModuleRunner } = await import("vite");
const { tailwindRune } = await import("tailwind-rune/plugins");

const exact = (find, replacement) => ({ find: new RegExp(`^${find.replace(/[/\-]/g, "\\$&")}$`), replacement });
const ALIAS = renderer === "preact" ? [
  exact("react", `${NM}/preact/compat/dist/compat.mjs`),
  exact("react-dom", `${NM}/preact/compat/dist/compat.mjs`),
  exact("rune-react/jsx-dev-runtime", `${NM}/preact/jsx-runtime/dist/jsxRuntime.mjs`),
  exact("rune-react/jsx-runtime", `${NM}/preact/jsx-runtime/dist/jsxRuntime.mjs`),
  exact("rune-react", resolve(here, "preact/index.ts")),
  exact("@prefresh/core", `${NM}/@prefresh/core/src/index.js`),
  exact("@prefresh/utils", `${NM}/@prefresh/utils/src/index.js`),
] : [
  exact("react", resolve(here, "solid/react-stub.ts")),
  exact("rune-solid-renderer", resolve(here, "solid/renderer.ts")),
  exact("rune-react", resolve(here, "solid/rune.ts")),
  exact("solid-js", `${NM}/solid-js/dist/dev.js`),
  exact("solid-js/store", `${NM}/solid-js/store/dist/dev.js`),
  exact("solid-js/universal", `${NM}/solid-js/universal/dist/dev.js`),
];

const PREFRESH_HEAD = `import "@prefresh/core";
import { flush as __pf_flush } from "@prefresh/utils";
const __pf_prevReg = self.$RefreshReg$ || (() => {});
const __pf_prevSig = self.$RefreshSig$ || (() => (t) => t);
self.$RefreshReg$ = (type, id) => self.__PREFRESH__.register(type, __PF_MODULE__ + " " + id);
self.$RefreshSig$ = () => { let status = "begin", saved; return (type, key, forceReset, getCustomHooks) => { if (!saved) saved = type; status = self.__PREFRESH__.sign(type || saved, key, forceReset, getCustomHooks, status); return type; }; };
`;
const PREFRESH_FOOT = `
self.$RefreshReg$ = __pf_prevReg; self.$RefreshSig$ = __pf_prevSig;
if (import.meta.hot) import.meta.hot.accept(() => { try { __pf_flush(); } catch (e) { console.error("[prefresh]", e?.stack ?? e); } });
`;

function babelPass() {
  return {
    name: `babel-${renderer}`,
    enforce: "pre",
    async transform(code, id) {
      if (!/\.tsx$/.test(id) || id.includes("node_modules")) return null;
      if (renderer === "preact" && (!/\/app\/src\//.test(id) || id.endsWith("/main.tsx"))) return null;
      if (renderer === "solid" && !id.includes("/opt/renderers/solid/")) return null;
      const r = await babel.transformAsync(code, {
        filename: id, babelrc: false, configFile: false, sourceMaps: true,
        parserOpts: { plugins: ["jsx", "typescript"] },
        plugins: renderer === "preact" ? [[req.resolve("@prefresh/babel-plugin"), { skipEnvCheck: true }]] : [[req.resolve("solid-refresh/babel"), { bundler: "vite" }]],
        presets: renderer === "solid" ? [[req("babel-preset-solid"), { generate: "universal", moduleName: "rune-solid-renderer", dev: true }]] : [],
      });
      if (renderer === "preact") return { code: PREFRESH_HEAD.replace("__PF_MODULE__", JSON.stringify(id)) + r.code + PREFRESH_FOOT, map: null };
      return { code: r.code, map: r.map };
    },
  };
}

const server = await createServer({
  root,
  configFile: false,
  appType: "custom",
  logLevel: "warn",
  server: { middlewareMode: true, ws: false },
  resolve: { alias: ALIAS },
  oxc: { jsx: { runtime: "automatic", importSource: "rune-react", development: true } },
  plugins: [tailwindRune({ css: resolve(root, "app/src/app.css"), include: /\/(app|packages|opt)\/.*\.(tsx|jsx|ts)$/ }), babelPass()],
  ssr: renderer === "preact"
    ? { external: ["preact", "clsx"], noExternal: ["@prefresh/core", "@prefresh/utils", "rune-react", "tailwind-rune", "live-query"] }
    : { external: ["clsx"], noExternal: ["solid-js", "solid-refresh", "rune-react", "tailwind-rune", "live-query"] },
});

// The frame after a saved change is the hot update (the app is idle while the driver edits).
let runner;
server.watcher.on("change", async (file) => {
  if (!/\.(tsx?|css)$/.test(file)) return; // not run/ logs and databases
  let save;
  try { save = { file: file.replace(root + "/", ""), mtime: statSync(file).mtimeMs, t: Date.now() }; } catch { return; }
  const { notifyOnNextCommit } = await runner.import("/opt/renderers/bridge.ts");
  notifyOnNextCommit().then(({ ms }) => out({ event: "hmr", file: save.file, saveToFrameMs: Math.round(ms - save.mtime), notifyToFrameMs: Math.round(ms - save.t) }));
});
runner = createServerModuleRunner(server.environments.ssr, { hmr: { logger: false } });
out({ event: "dev-ready", ms: Date.now() - workerData.launchedAt, renderer });
try {
  await runner.import("/" + entry.replace(root + "/", ""));
} catch (e) {
  out({ event: "entry-error", error: String(e?.stack ?? e) });
}
