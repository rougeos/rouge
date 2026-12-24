// Trial only (T1146): the picture tool on the framework's own entries, with the repair and without,
// by turns, timed; and whether the two make the same pictures.
//   node entries-time.mjs OUT NEW.node BASE.node
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const KIT = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
const [out, repaired, base] = process.argv.slice(2).map((p) => resolve(p));
const took = { new: [], base: [] };
let failed = 0;
const run = (name, addon, i) => {
  const to = join(out, `${name}-${i}`);
  mkdirSync(to, { recursive: true });
  const t = performance.now();
  const r = spawnSync(process.execPath, [join(KIT, "packages/canvas/node/cli.mjs"), "snapshot", join(KIT, "apps/canvas/entries"), "--out", to], { cwd: KIT, env: { ...process.env, KIT_ADDON: addon }, encoding: "utf8", timeout: 200_000 });
  const s = (performance.now() - t) / 1000;
  if (r.status !== 0) { failed++; console.log(`  ${name} ${i}: ended with ${r.status ?? r.signal}: ${(r.stderr ?? "").trim().split("\n").slice(-2).join(" | ").slice(0, 400)}`); }
  if (i) took[name].push(s);
  console.log(`  ${name} ${i}${i ? "" : " (not counted: the first)"}: ${s.toFixed(1)} s, ${readdirSync(to).length} files, still moving ${(r.stderr?.match(/still moving/g) ?? []).length}`);
};
run("new", repaired, 0);
for (let i = 1; i <= 3; i++) { run("base", base, i); run("new", repaired, i); }
const middle = (xs) => [...xs].sort((a, b) => a - b)[xs.length >> 1];
const [a, b] = [middle(took.new), middle(took.base)];
const files = readdirSync(join(out, "base-1")).filter((f) => f.endsWith(".png"));
const other = files.filter((f) => { try { return !readFileSync(join(out, "base-1", f)).equals(readFileSync(join(out, "new-1", f))); } catch { return true; } });
console.log(`NOTE entries.pictures: ${files.length} pictures, ${other.length} not the same bytes${other.length ? `: ${other.slice(0, 8).join(", ")}` : ""}`);
console.log(`${!failed && a <= b * 1.1 ? "PASS" : "FAIL"} entries.time: the middle of three ${a.toFixed(1)} s with the repair, ${b.toFixed(1)} s without (${((a / b - 1) * 100).toFixed(1)} percent), ${failed} runs failed`);
process.exit(!failed && a <= b * 1.1 ? 0 : 1);
