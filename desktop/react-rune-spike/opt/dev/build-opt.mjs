// Production bundles for the optimisation round. Same settings as dev/build.mjs (one minified
// ESM file, React in production mode, classes compiled), with variants:
//   node opt/dev/build-opt.mjs [--entry opt/app/main.tsx] [--out dist-opt/app.mjs] [--format esm|cjs]
//                              [--target node|qjs] [--no-minify]
// --target qjs: no Node built-ins; node:* imports resolve to opt/qjs/shims/*, and the runtime
// seam (packages/rune-react/src/platform.ts) is replaced by opt/qjs/platform-qjs.ts.
import { build } from "esbuild";
import { statSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { tailwindRuneEsbuild } from "tailwind-rune/plugins";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const argv = process.argv.slice(2);
const opt = (k, d) => { const i = argv.indexOf(k); return i >= 0 ? argv[i + 1] : d; };
const flag = (k) => argv.includes(k);
const entry = opt("--entry", "opt/app/main.tsx");
const outfile = opt("--out", "dist-opt/app.mjs");
const target = opt("--target", "node");
const format = opt("--format", "esm");

const plugins = [tailwindRuneEsbuild({ css: resolve(root, "app/src/app.css") })];
if (target === "qjs") {
  plugins.unshift({
    name: "qjs-seam",
    setup(b) {
      b.onResolve({ filter: /^node:/ }, (a) => ({ path: resolve(root, `opt/qjs/shims/${a.path.slice(5).replace("/", "-")}.ts`) }));
      b.onResolve({ filter: /platform(\.ts)?$/ }, (a) =>
        a.importer.includes("/packages/") || a.path === "rune-react/platform" ? { path: resolve(root, "opt/qjs/platform-qjs.ts") } : null);
    },
  });
}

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
  banner: target === "qjs" || format === "cjs" ? undefined : { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins,
  logLevel: "warning",
  metafile: true,
});
console.log(`${outfile}: ${(statSync(resolve(root, outfile)).size / 1024).toFixed(0)} KiB in ${Math.round(performance.now() - t0)} ms, ${r.warnings.length} warnings`);
