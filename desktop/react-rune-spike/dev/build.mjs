// Production bundle: one minified ESM file per entry, React in production mode, classes compiled.
//   node dev/build.mjs [entry=app/src/main.tsx] [out=dist/app.mjs]
import { build } from "esbuild";
import { statSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { tailwindRuneEsbuild } from "tailwind-rune/plugins";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const entry = process.argv[2] ?? "app/src/main.tsx";
const outfile = process.argv[3] ?? "dist/app.mjs";
const t0 = performance.now();
const r = await build({
  entryPoints: [resolve(root, entry)],
  outfile: resolve(root, outfile),
  bundle: true,
  platform: "node",
  format: "esm",
  target: "es2023",
  minify: true,
  jsx: "automatic",
  jsxImportSource: "rune-react",
  define: { "process.env.NODE_ENV": '"production"' },
  external: ["bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [tailwindRuneEsbuild({ css: resolve(root, "app/src/app.css") })],
  logLevel: "warning",
  metafile: true,
});
console.log(`${outfile}: ${(statSync(resolve(root, outfile)).size / 1024).toFixed(0)} KiB in ${Math.round(performance.now() - t0)} ms, ${r.warnings.length} warnings`);
