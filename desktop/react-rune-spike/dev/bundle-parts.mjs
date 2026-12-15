// Where the production bundle's bytes come from, by package:  node dev/bundle-parts.mjs
import { build } from "esbuild";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { tailwindRuneEsbuild } from "tailwind-rune/plugins";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const r = await build({
  entryPoints: [resolve(root, "app/src/main.tsx")], bundle: true, write: false, platform: "node", format: "esm",
  target: "es2023", minify: true, jsx: "automatic", jsxImportSource: "rune-react", metafile: true, logLevel: "error",
  define: { "process.env.NODE_ENV": '"production"' }, external: ["bun:sqlite", "bun:jsc", "node:*"],
  plugins: [tailwindRuneEsbuild({ css: resolve(root, "app/src/app.css") })],
});
const parts = {};
for (const out of Object.values(r.metafile.outputs)) {
  for (const [file, { bytesInOutput }] of Object.entries(out.inputs)) {
    const m = file.match(/node_modules\/((?:@[^/]+\/)?[^/]+)/);
    const key = m ? m[1] : file.startsWith("packages/") ? file.split("/").slice(0, 2).join("/") : "app";
    parts[key] = (parts[key] ?? 0) + bytesInOutput;
  }
}
const total = Object.values(parts).reduce((a, b) => a + b, 0);
for (const [k, v] of Object.entries(parts).sort((a, b) => b[1] - a[1])) console.log(`${k.padEnd(28)} ${(v / 1024).toFixed(1).padStart(7)} KiB`);
console.log(`${"total".padEnd(28)} ${(total / 1024).toFixed(1).padStart(7)} KiB`);
