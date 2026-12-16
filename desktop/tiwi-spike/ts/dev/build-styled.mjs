// Production bundle of the demo with the styled screens (dev/build.mjs of the React layer, with
// the styled-component step in front of the Tailwind step).
//   node dev/build-styled.mjs [entry=app/src/styled/main.tsx] [out=dist/app-styled.mjs]
import { build } from "esbuild";
import { statSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { tiwiRuneEsbuild } from "tiwi-rune/plugins";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const entry = process.argv[2] ?? "app/src/styled/main.tsx";
const outfile = process.argv[3] ?? "dist/app-styled.mjs";
const t0 = performance.now();
const r = await build({
  entryPoints: [resolve(root, entry)],
  outfile: resolve(root, outfile),
  bundle: true,
  platform: "node",
  format: "esm",
  target: "es2023",
  minify: process.env.NO_MINIFY ? false : true,
  jsx: "automatic",
  jsxImportSource: "rune-react",
  define: { "process.env.NODE_ENV": '"production"' },
  external: ["bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [tiwiRuneEsbuild({ css: resolve(root, "app/src/app.css") })],
  logLevel: "warning",
  metafile: true,
});
console.log(`${outfile}: ${(statSync(resolve(root, outfile)).size / 1024).toFixed(1)} KiB in ${Math.round(performance.now() - t0)} ms, ${r.warnings.length} warnings`);
if (process.env.META) {
  const inputs = Object.entries(r.metafile.outputs[Object.keys(r.metafile.outputs)[0]].inputs)
    .filter(([k]) => /tiwi|tailwind-rune|styled/.test(k)).map(([k, v]) => `${v.bytesInOutput}\t${k}`);
  console.log(inputs.join("\n"));
}
