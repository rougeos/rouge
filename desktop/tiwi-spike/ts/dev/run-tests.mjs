// The ported Tiwi tests, run through the build step (as an app would be), then the type tests.
//   node dev/run-tests.mjs        (needs react-test-renderer 19.3.1 in node_modules, see dev/sync-ts.sh)
import { build } from "esbuild";
import { spawnSync } from "node:child_process";
import { copyFileSync, writeFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { tiwiRuneEsbuild } from "tiwi-rune/plugins";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const out = resolve(root, "run/tiwi.test.mjs");
const diags = [];
await build({
  entryPoints: [resolve(root, "packages/tiwi-rune/test/tiwi.test.tsx")],
  outfile: out,
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "rune-react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "node:*"],
  plugins: [tiwiRuneEsbuild({ css: resolve(root, "app/src/app.css") })],
  logLevel: "error",
}).then((r) => diags.push(...r.warnings));
console.log(`build warnings: ${diags.length}`);
for (const w of diags) console.log(`  ${w.location?.file?.replace(root + "/", "")}:${w.location?.line}: ${w.text}`);
const t = spawnSync(process.execPath, ["--preserve-symlinks", "--test", "--test-reporter=spec", out], { cwd: root, encoding: "utf8" });
process.stdout.write(t.stdout + t.stderr);

// Types: the ported type tests must be clean; the error file records the messages.
const tsc = resolve(root, "node_modules/.bin/tsc");
const a = spawnSync(tsc, ["-p", "tsconfig.styled.json"], { cwd: root, encoding: "utf8" });
console.log(`\ntsc -p tsconfig.styled.json (app, packages, ported type tests): exit ${a.status}\n${a.stdout}`);
copyFileSync(resolve(root, "packages/tiwi-rune/test/typeErrors.tsx.txt"), resolve(root, "packages/tiwi-rune/test/typeErrors.tsx"));
const b = spawnSync(tsc, ["-p", "tsconfig.styled.json"], { cwd: root, encoding: "utf8" });
writeFileSync(resolve(root, "results/type-errors.txt"), b.stdout);
console.log(`with typeErrors.tsx: exit ${b.status}\n${b.stdout}`);
spawnSync("rm", ["-f", resolve(root, "packages/tiwi-rune/test/typeErrors.tsx")]);
process.exit(t.status || a.status ? 1 : 0);
