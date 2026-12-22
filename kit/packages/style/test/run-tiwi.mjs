// The styled-component tests: Tiwi's own tests ported to our entry (tiwi.test.tsx), built with
// the esbuild plugin as an app is, then run; then the type tests (typeTests.tsx must type-check,
// typeErrors.tsx.txt must fail with the expected messages).
//   node test/run-tiwi.mjs        (from the package; part of `npm test`)
import { build } from "esbuild";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, rmSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { styleCompilerEsbuild } from "../src/plugins.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const outDir = resolve(here, "../node_modules/.cache/style-tests");
mkdirSync(outDir, { recursive: true });
const out = resolve(outDir, "tiwi.test.mjs");

let failed = false;
const r = await build({
  entryPoints: [resolve(here, "tiwi.test.tsx")],
  outfile: out,
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "node:*"],
  plugins: [styleCompilerEsbuild({ css: resolve(here, "fixture.css") })],
  sourcemap: "inline",
  logLevel: "silent",
}).catch((e) => { failed = true; console.error(e.message); return null; });
if (r?.warnings.length) for (const w of r.warnings) console.log(`warning: ${w.location?.file}:${w.location?.line}: ${w.text}`);

if (!failed) {
  // Run from the package so `react` and `react-test-renderer` resolve from the workspace.
  const t = spawnSync(process.execPath, ["--enable-source-maps", "--test", out], { cwd: resolve(here, ".."), encoding: "utf8", env: { ...process.env, NODE_PATH: "" } });
  process.stdout.write(t.stdout + t.stderr);
  if (t.status) failed = true;
}

// Types. tsc from the workspace, at the repository's root.
const tsc = resolve(here, "../../../../node_modules/.bin/tsc");
const a = spawnSync(tsc, ["-p", resolve(here, "tsconfig.json")], { encoding: "utf8" });
console.log(`types: typeTests.tsx and the ported tests: tsc exit ${a.status}${a.stdout ? "\n" + a.stdout : ""}`);
if (a.status) failed = true;
const errFile = resolve(here, "typeErrors.tsx");
copyFileSync(resolve(here, "typeErrors.tsx.txt"), errFile);
const b = spawnSync(tsc, ["-p", resolve(here, "tsconfig.json")], { encoding: "utf8" });
rmSync(errFile);
const expected = [
  [/typeErrors\.tsx\(13,/, "$size=\"huge\" is rejected"],
  [/typeErrors\.tsx\(14,/, "$isUrgent=\"yes\" is rejected"],
  [/typeErrors\.tsx\(15,/, "a variant without its $ is rejected"],
  [/typeErrors\.tsx\(16,/, "a default naming no variant value is rejected"],
];
for (const [re, what] of expected) {
  const ok = re.test(b.stdout);
  console.log(`${ok ? "ok" : "NOT OK"}: ${what}`);
  if (!ok) failed = true;
}
process.exit(failed ? 1 : 0);
