// Compiles components.tsx with the style compiler (esbuild plugin, as an app is built), runs it,
// and prints what it prints: {case: style} for the Rust component equality test.
//   node components.mjs > ts-components.json
import { build } from "esbuild";
import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { styleCompilerEsbuild } from "../../packages/style/src/plugins.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const pkg = resolve(here, "../../packages/style");
const outDir = resolve(pkg, "node_modules/.cache/style-conformance");
mkdirSync(outDir, { recursive: true });
const out = resolve(outDir, "components.mjs");
await build({
  entryPoints: [resolve(here, "components.tsx")],
  outfile: out,
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "node:*"],
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});
// Run from the style package so react and react-test-renderer resolve from the workspace.
const r = spawnSync(process.execPath, [out], { cwd: pkg, encoding: "utf8" });
process.stderr.write(r.stderr.split("\n").filter((l) => !l.includes("react-test-renderer is deprecated")).join("\n"));
process.stdout.write(r.stdout);
process.exit(r.status ?? 1);
