// Step 3 bundles: React with the React Compiler, Preact and Solid, all against the same patch
// protocol. Same esbuild settings as opt/dev/build-opt.mjs (one minified ESM file, production
// mode, classes compiled); the source pipeline per file is:
//   [--no-memo text transform] -> Tailwind (className -> tw) -> [Babel: React Compiler | Solid] -> esbuild (TS, JSX, bundle)
//
//   node opt/renderers/build.mjs --renderer react|preact|solid [--compiler] [--no-memo]
//        [--out dist-opt/x.mjs] [--entry ...] [--no-minify] [--report FILE.json] [--compiler-log FILE.json]
//
// --no-memo removes the hand-written memo(...) around TaskRow, BenchRow and FilterRow at build time
// (the files are not edited). Packages for Babel, the compiler, Preact and Solid come from
// opt/renderers/node_modules (opt/renderers/package.json); React and the rest from the proof's.
import { build } from "esbuild";
import { readFile, writeFile, mkdir } from "node:fs/promises";
import { statSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
import { createResolver } from "tailwind-rune/resolve";
import { transformSource } from "tailwind-rune/transform";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const req = createRequire(resolve(here, "package.json"));
const argv = process.argv.slice(2);
const opt = (k, d) => { const i = argv.indexOf(k); return i >= 0 ? argv[i + 1] : d; };
const flag = (k) => argv.includes(k);
const renderer = opt("--renderer", "react");
const compiler = flag("--compiler");
const noMemo = flag("--no-memo");
// --target qjs: the embedded engines' seam, as opt/dev/build-opt.mjs (node:* to opt/qjs/shims,
// the platform module to opt/qjs/platform-qjs.ts); --format iife for JavaScriptCore.
const target = opt("--target", "node");
const format = opt("--format", "esm");
const entry = opt("--entry", renderer === "solid" ? "opt/renderers/solid/main.tsx" : "opt/app/main.tsx");
const outfile = opt("--out", `dist-opt/${renderer}${compiler ? "-rc" : ""}${noMemo ? "-nomemo" : ""}.mjs`);
const rel = (p) => p.replace(root + "/", "");

// ------------------------------------------------------------------ per-file source pipeline

const MEMO_ROWS = /\bmemo\(function (TaskRow|BenchRow|FilterRow)\b/g;
const compilerEvents = [];
let babel, reactCompiler, solidPreset;
if (compiler || renderer === "solid") babel = req("@babel/core");
if (compiler) reactCompiler = req("babel-plugin-react-compiler");
if (renderer === "solid") solidPreset = req("babel-preset-solid");

const cssFile = resolve(root, "app/src/app.css");
let twResolver;
// The measurement hooks write globals during render (a row's render counter, the probe's setter
// for the filter and the screen). The compiler rejects such a component whole ("This value cannot
// be modified") and leaves it uncompiled, which would hide exactly the rows we measure. With
// --compiler they are rewritten into calls of module functions, which it accepts; same effect.
const COUNTER = /(?:\bg|\(globalThis as any\))\.(__\w+) = \(?(?:g|\(globalThis as any\))\.\1 \?\? 0\)? \+ 1;/g;
const SETTER = /\bg\.(__set\w+) = (\w+);/g;
const HOOK_FNS = `\nfunction __rrBump(k: string) { const o = globalThis as any; o[k] = (o[k] ?? 0) + 1; }\nfunction __rrSet(k: string, v: unknown) { (globalThis as any)[k] = v; }\n`;

async function pipeline(code, path) {
  if (noMemo) code = code.replace(MEMO_ROWS, (_m, name) => `(function ${name}`);
  if (compiler && (code.search(COUNTER) >= 0 || code.search(SETTER) >= 0)) {
    code = code.replace(COUNTER, (_m, k) => `__rrBump(${JSON.stringify(k)});`).replace(SETTER, (_m, k, v) => `__rrSet(${JSON.stringify(k)}, ${v});`) + HOOK_FNS;
  }
  twResolver ??= await createResolver({ cssFile });
  const tw = transformSource(code, path, twResolver, {});
  const diagnostics = tw?.diagnostics ?? [];
  if (tw) code = tw.code;
  if (path.endsWith(".tsx") && (compiler || renderer === "solid")) {
    const r = await babel.transformAsync(code, {
      filename: path,
      babelrc: false,
      configFile: false,
      sourceMaps: false,
      compact: false,
      // TSX in, TSX out: Babel only parses the types; esbuild strips them afterwards.
      parserOpts: { plugins: ["jsx", "typescript"] },
      plugins: compiler ? [[reactCompiler, { target: "19", logger: { logEvent: (file, ev) => compilerEvents.push({ file: rel(file ?? path), ...ev }) } }]] : [],
      presets: renderer === "solid" ? [[solidPreset, { generate: "universal", moduleName: "rune-solid-renderer" }]] : [],
    });
    code = r.code;
  }
  return { code, diagnostics };
}

const sourcePlugin = {
  name: "rune-sources",
  setup(b) {
    b.onLoad({ filter: /\.(tsx|ts)$/ }, async (args) => {
      if (args.path.includes("node_modules")) return null;
      const { code, diagnostics } = await pipeline(await readFile(args.path, "utf8"), args.path);
      const toMsg = (d) => ({ text: d.message, location: { file: d.file, line: d.line, column: d.column - 1 } });
      return {
        contents: code,
        loader: args.path.endsWith("x") ? "tsx" : "ts",
        errors: diagnostics.filter((d) => d.level === "error").map(toMsg),
        warnings: diagnostics.filter((d) => d.level === "warning").map(toMsg),
      };
    });
  },
};

// ------------------------------------------------------------------ module aliases per renderer

const R = (p) => resolve(here, p);
const fromRenderers = (b, spec) => b.resolve(spec, { resolveDir: here, kind: "import-statement" });
const ALIASES = {
  react: {},
  preact: {
    react: "preact/compat",
    "react-dom": "preact/compat",
    "react/jsx-runtime": "preact/jsx-runtime",
    "rune-react/jsx-runtime": "preact/jsx-runtime",
    "rune-react": R("preact/index.ts"),
  },
  solid: {
    // live-query's hooks module imports React; the Solid port only uses its LiveDb class.
    react: R("solid/react-stub.ts"),
    "rune-solid-renderer": R("solid/renderer.ts"),
    "rune-react": R("solid/rune.ts"), // for opt/app/probe.ts

    // The browser builds: under Node's export condition solid-js resolves to its server renderer.
    "solid-js": R("node_modules/solid-js/dist/solid.js"),
    "solid-js/store": R("node_modules/solid-js/store/dist/store.js"),
    "solid-js/universal": R("node_modules/solid-js/universal/dist/universal.js"),
  },
}[renderer];

const aliasPlugin = {
  name: "renderer-aliases",
  setup(b) {
    const names = Object.keys(ALIASES);
    if (!names.length) return;
    const filter = new RegExp(`^(${names.map((n) => n.replace(/[/\-]/g, "\\$&")).join("|")})$`);
    b.onResolve({ filter }, async (a) => {
      const to = ALIASES[a.path];
      if (to.startsWith("/")) return { path: to };
      const r = await fromRenderers(b, to);
      return r.errors.length ? { errors: r.errors } : { path: r.path };
    });
  },
};

// ------------------------------------------------------------------ build

const qjsSeam = {
  name: "qjs-seam",
  setup(b) {
    b.onResolve({ filter: /^node:/ }, (a) => ({ path: resolve(root, `opt/qjs/shims/${a.path.slice(5).replace("/", "-")}.ts`) }));
    b.onResolve({ filter: /platform(\.ts)?$/ }, (a) =>
      a.importer.includes("/packages/") || a.path === "rune-react/platform" ? { path: resolve(root, "opt/qjs/platform-qjs.ts") } : null);
  },
};

const t0 = performance.now();
const r = await build({
  entryPoints: [resolve(root, entry)],
  outfile: resolve(root, outfile),
  bundle: true,
  platform: target === "qjs" ? "neutral" : "node",
  mainFields: ["module", "main"],
  format,
  target: "es2023",
  minify: !flag("--no-minify"),
  jsx: "automatic",
  jsxImportSource: "rune-react",
  define: { "process.env.NODE_ENV": '"production"' },
  external: target === "qjs" ? [] : ["bun:sqlite", "bun:jsc", "node:*"],
  banner: target === "qjs" ? undefined : { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: target === "qjs" ? [qjsSeam, aliasPlugin, sourcePlugin] : [aliasPlugin, sourcePlugin],
  logLevel: "warning",
  metafile: true,
});
const size = statSync(resolve(root, outfile)).size;

// The renderer's share of the bundle: the framework, its runtime and our protocol client.
const RENDERER = /node_modules\/(react|react-dom|react-reconciler|scheduler|preact|solid-js)\/|packages\/rune-react\/src\/(reconciler|index|jsx-runtime|VirtualList)|opt\/renderers\/(bridge|preact\/index|solid\/renderer)\./;
const out = Object.values(r.metafile.outputs)[0];
const parts = {};
let rendererBytes = 0;
for (const [p, v] of Object.entries(out.inputs)) {
  const key = p.includes("node_modules/") ? p.replace(/^.*node_modules\/((@[^/]+\/)?[^/]+).*$/, "$1") : p.replace(/^.*?(app|packages|opt)\//, "$1/");
  parts[key] = (parts[key] ?? 0) + v.bytesInOutput;
  if (RENDERER.test(p)) rendererBytes += v.bytesInOutput;
}
const report = { renderer, compiler, noMemo, bundle: outfile, bundleBytes: size, rendererBytes, inputBytes: Object.values(out.inputs).reduce((s, v) => s + v.bytesInOutput, 0), parts: Object.fromEntries(Object.entries(parts).sort((a, b) => b[1] - a[1])) };
if (opt("--report")) { await mkdir(dirname(resolve(root, opt("--report"))), { recursive: true }); await writeFile(resolve(root, opt("--report")), JSON.stringify(report, null, 1)); }
if (compiler) {
  const by = {};
  for (const e of compilerEvents) by[e.kind] = (by[e.kind] ?? 0) + 1;
  const brief = compilerEvents.map((e) => ({ file: e.file, kind: e.kind, fn: e.fnName ?? null, memoSlots: e.memoSlots, reason: e.detail?.reason ?? e.detail?.options?.reason ?? e.reason ?? undefined }));
  if (opt("--compiler-log")) await writeFile(resolve(root, opt("--compiler-log")), JSON.stringify({ by, events: brief }, null, 1));
  console.log("compiler:", JSON.stringify(by));
}
console.log(`${outfile}: ${(size / 1024).toFixed(0)} KiB (renderer ${(rendererBytes / 1024).toFixed(0)} KiB) in ${Math.round(performance.now() - t0)} ms, ${r.warnings.length} warnings`);
