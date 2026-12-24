// Trial only (T1146): how often the picture tool's shot of a large image is blank on macOS, at rest
// and under a load made on purpose; then timed shots after `idle` where blanks were seen.
//   node run.mjs OUT NAME   NAME is said in every line; TOOL=… names another tool and HOGS=0 makes no load, to try this file
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, readdirSync } from "node:fs";
import { cpus, loadavg } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateSync } from "node:zlib";

const here = dirname(fileURLToPath(import.meta.url));
const KIT = resolve(here, "../../../..");
const OUT = resolve(process.argv[2]);
const NAME = process.argv[3] ?? "blank";
const TOOL = process.env.TOOL ?? join(KIT, "packages/canvas/node/cli.mjs");
const say = (s) => process.stdout.write(`${s}\n`);

/** Whether the shot lacks its image: by its pixels. The sky is blue, the empty box is gray. */
export function isBlank(path, scale = 2) {
  const b = readFileSync(path);
  const width = b.readUInt32BE(16), channels = { 2: 3, 6: 4 }[b[25]];
  if (!channels || b[24] !== 8 || b[28]) throw new Error(`${path}: a kind of PNG not read here`);
  const parts = [];
  for (let at = 8; at < b.length; ) {
    const n = b.readUInt32BE(at);
    if (b.toString("latin1", at + 4, at + 8) === "IDAT") parts.push(b.subarray(at + 8, at + 8 + n));
    at += n + 12;
  }
  const raw = inflateSync(Buffer.concat(parts));
  const line = width * channels;
  let before = new Uint8Array(line);
  const seen = [];
  const [ys, xs] = [[88, 408], [88, 408, 728]].map((at) => at.map((n) => (n * scale) / 2));
  for (let y = 0; y <= ys[1]; y++) {
    const filter = raw[y * (line + 1)], from = y * (line + 1) + 1, row = new Uint8Array(line);
    for (let i = 0; i < line; i++) {
      const a = i < channels ? 0 : row[i - channels], u = before[i], c = i < channels ? 0 : before[i - channels];
      const p = a + u - c, pa = Math.abs(p - a), pu = Math.abs(p - u), pc = Math.abs(p - c);
      const guess = [0, a, u, (a + u) >> 1, pa <= pu && pa <= pc ? a : pu <= pc ? u : c][filter];
      row[i] = raw[from + i] + guess;
    }
    // Inside the squares, off their lines and dots: a box at (48, 48), squares of 160 (or 111) pixels.
    if (ys.includes(y)) for (const x of xs) seen.push([...row.subarray(x * channels, x * channels + 3)]);
    before = row;
  }
  const gray = seen.filter(([r, , bl]) => Math.abs(r - bl) < 12).length;
  if (gray !== 0 && gray !== seen.length) throw new Error(`${path}: neither blank nor whole: ${JSON.stringify(seen)}`);
  return gray === seen.length;
}

const LIMIT = 60_000;
/** One process, as on the owner's machine (nice 15), ended after a minute. */
const run = (args, env = {}) => spawnSync("nice", ["-n", "15", process.execPath, ...args], { cwd: join(KIT, ".."), env: { ...process.env, ...env }, encoding: "utf8", timeout: LIMIT });

function series(name, times, budget, scale = 2) {
  const t0 = Date.now();
  const blanks = {};
  let ran = 0, failed = 0, told = 0;
  for (let i = 1; i <= times && Date.now() - t0 < budget; i++) {
    const out = join(OUT, `${name}-${i}`);
    const t = Date.now();
    const r = run([TOOL, "snapshot", join(here, "entries"), "--out", out, "--scale", String(scale)]);
    if (r.status !== 0) { failed++; say(`  ${name} ${i}: the tool ended with ${r.status ?? r.signal}: ${(r.stderr ?? "").trim().split("\n").at(-1)}`); continue; }
    ran++;
    const marks = [];
    for (const f of readdirSync(out).filter((f) => f.endsWith(".png")).sort().reverse()) {
      const [, entry, mode] = /--(q\d).*\.(light|dark)\.png$/.exec(f);
      const blank = isBlank(join(out, f), scale);
      const key = `${entry}.${mode}`;
      blanks[key] = (blanks[key] ?? 0) + (blank ? 1 : 0);
      marks.push(`${key}=${blank ? "BLANK" : "ok"}`);
    }
    const moving = (r.stderr.match(/still moving/g) ?? []).length;
    told += moving;
    say(`  ${name} ${i}: ${marks.sort().join(" ")} (${((Date.now() - t) / 1000).toFixed(1)} s, load ${loadavg()[0].toFixed(0)}, told as still moving ${moving})`);
  }
  const sum = Object.values(blanks).reduce((a, b) => a + b, 0);
  say(`${ran ? "NOTE" : "FAIL"} ${NAME}.${name}: ${sum} blank shots in ${ran} runs of 6 shots, ${failed} runs failed, ${told} told as still moving; by entry ${JSON.stringify(blanks)}`);
  return { ran, sum };
}

function timed(name, times, isTraced) {
  const file = join(OUT, "trial.mjs");
  const made = spawnSync("python3", [join(here, "make.py"), file], { encoding: "utf8" });
  if (made.status !== 0) { say(`FAIL ${NAME}.trial: ${made.stderr}`); return; }
  for (let i = 1; i <= times; i++) {
    const out = join(OUT, `trial-${name}-${isTraced ? "traced" : "plain"}-${i}`);
    mkdirSync(out, { recursive: true });
    const r = run([file, join(here, "entries"), out, "2"], isTraced ? { KIT_IMAGE_TRACE: "1" } : {});
    say(`  timed ${name}, trace ${isTraced ? "on" : "off"}, ${i}: exit ${r.status ?? r.signal}`);
    let shot = "";
    for (const l of (r.stdout ?? "").split("\n")) {
      const head = /^(\S+) (light|dark) idle at/.exec(l), one = /^  #(\d+) /.exec(l);
      if (head) shot = `${head[1]}.${head[2]}`;
      // The later shots say little once the image is there: the first four of each are enough.
      if (one && Number(one[1]) > 3 && !isBlank(join(out, `${shot}.${one[1]}.png`))) continue;
      const mark = one ? (isBlank(join(out, `${shot}.${one[1]}.png`)) ? " BLANK" : " ok") : "";
      if (l.trim()) say(`    ${l.replace(/picture \[[^\]]*\] /, "").slice(0, 170)}${mark}`);
    }
  }
}

mkdirSync(OUT, { recursive: true });
say(`NOTE ${NAME}.machine: ${cpus().length} processors, load ${loadavg()[0].toFixed(1)}`);
const rest = series("rest", 10, 120_000);
const hogs = Array.from({ length: Number(process.env.HOGS ?? cpus().length * 4) }, () => spawn("/usr/bin/yes", [], { stdio: "ignore" }));
let load, single;
try {
  spawnSync("sleep", ["5"]);
  load = series("load", 10, 200_000);
  single = series("load-1x", 5, 100_000, 1);
  if (load.sum) { timed("load", 3, true); timed("load", 2, false); }
} finally {
  for (const h of hogs) h.kill("SIGKILL");
}
if (rest.sum) { spawnSync("sleep", ["5"]); timed("rest", 3, true); timed("rest", 2, false); }
// The base's own code is there to be counted, not judged.
const all = [rest, load, single], ran = all.map((s) => s.ran).join(" + "), sum = rest.sum + load.sum + single.sum;
const isGood = rest.ran === 10 && load.ran === 10 && single.ran === 5 && sum === 0;
say(`${NAME === "base" ? "NOTE" : isGood ? "PASS" : "FAIL"} ${NAME}.none-is-blank: ${sum} blank in ${ran} runs of 6 shots (at rest, under load, under load at 1x)`);
process.exit(NAME === "base" || isGood ? 0 : 1);
