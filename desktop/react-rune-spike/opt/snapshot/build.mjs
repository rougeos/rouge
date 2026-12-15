// The start-up snapshot's script: one CommonJS file (a snapshot entry cannot be an ES module),
// with the one dynamic import of the runtime seam (`import("node:sqlite")`) made synchronous,
// since a snapshot's deserialised main cannot rely on dynamic import.
//   node opt/snapshot/build.mjs  ->  dist-opt/snap-entry.cjs
import { build } from "esbuild";
import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { tailwindRuneEsbuild } from "tailwind-rune/plugins";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const tw = tailwindRuneEsbuild({ css: resolve(root, "app/src/app.css") });
await build({
  entryPoints: [resolve(root, "opt/snapshot/entry.ts")],
  outfile: resolve(root, "dist-opt/snap-entry.cjs"),
  bundle: true, platform: "node", format: "cjs", target: "es2023", minify: true,
  jsx: "automatic", jsxImportSource: "rune-react",
  define: { "process.env.NODE_ENV": '"production"', "import.meta.url": "undefined" },
  external: ["bun:sqlite", "bun:jsc", "node:*"],
  logLevel: "error",
  plugins: [
    {
      name: "sync-sqlite",
      setup(b) {
        b.onLoad({ filter: /rune-react\/src\/platform\.ts$/ }, async (a) => ({
          contents: (await readFile(a.path, "utf8")).replace('await import("node:sqlite")', 'process.getBuiltinModule("node:sqlite")'),
          loader: "ts",
        }));
      },
    },
    tw,
  ],
});
console.log("dist-opt/snap-entry.cjs");
