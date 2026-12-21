// Throwaway spike (T135, kit/docs/proposals/interface-thread-code.md): functions written in
// JavaScript, run on Node's main thread (the framework's interface thread, where the drawing loop
// holds it inside a native call) while the app's code runs busy in a worker. Measures the two
// numbers that decide it: the cost of one call, and the worst pause over a minute of calls.
//
//   node main.mjs ADDON [SECONDS]
import { Worker } from "node:worker_threads";
import { createRequire } from "node:module";
import { PerformanceObserver } from "node:perf_hooks";
import vm from "node:vm";
import v8 from "node:v8";
import os from "node:os";

const require = createRequire(import.meta.url);
const addon = require(process.argv[2]);
const SECONDS = Number(process.argv[3] ?? 60);

// The main isolate's garbage collections, delivered once a run has returned.
const gcs = [];
new PerformanceObserver((list) => {
  for (const e of list.getEntries()) {
    gcs.push({ kind: e.detail?.kind ?? e.kind, ms: e.duration });
  }
}).observe({ entryTypes: ["gc"] });
const settle = () => new Promise((r) => setTimeout(r, 200));

const fmt = (ns) => (ns / 1e3).toFixed(1);
async function report(name, d) {
  await settle();
  const s = Float64Array.from(d).sort();
  const q = (p) => s[Math.min(s.length - 1, Math.floor(p * s.length))];
  const over = (ms) => s.filter((v) => v > ms * 1e6).length;
  const g = gcs.splice(0);
  const gmax = g.reduce((m, e) => Math.max(m, e.ms), 0);
  const kinds = {};
  for (const e of g) {
    kinds[e.kind] = (kinds[e.kind] ?? 0) + 1;
  }
  console.log(
    `${name.padEnd(34)} calls ${String(s.length).padStart(8)}  median ${fmt(q(0.5))} us  p99 ${fmt(q(0.99))} us  ` +
      `p99.9 ${fmt(q(0.999))} us  max ${fmt(s[s.length - 1])} us  >1ms ${over(1)}  >4ms ${over(4)}  >8ms ${over(8)}  ` +
      `errors ${addon.errors()}  main-isolate GCs ${g.length} ${JSON.stringify(kinds)} longest ${gmax.toFixed(2)} ms  ` +
      `heap ${(v8.getHeapStatistics().used_heap_size / 1e6).toFixed(1)} MB`,
  );
}

// The functions an app would write, as they would arrive once lifted out of a component.
const W = 1440, H = 900, w = 400, h = 300;
const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), hi);
const guides = Array.from({ length: 200 }, (_, i) => (i * 37) % 1400);
const out = new Float64Array(2);
const fns = {
  // Stay within the screen, below a 28-point menu bar: a new two-number array per call.
  "within (array)": (x, y) => [clamp(x, 0, W - w), clamp(y, 28, H - h)],
  // The same, written into memory the native side reads: no allocation per call.
  "within (shared memory)": (x, y) => {
    out[0] = clamp(x, 0, W - w);
    out[1] = clamp(y, 28, H - h);
  },
  // Snap the left and right edges to the nearest of 200 guides within 8 points.
  "snap to 200 guides": (x, y) => {
    let best = x, d = 8;
    for (const g of guides) {
      const a = Math.abs(g - x), b = Math.abs(g - (x + w));
      if (a < d) { d = a; best = g; }
      if (b < d) { d = b; best = g - w; }
    }
    return [best, clamp(y, 28, H - h)];
  },
  // A careless function: 2,000 objects of garbage per call.
  "careless (2,000 objects a call)": (x, y) => {
    const junk = [];
    for (let i = 0; i < 2000; i++) {
      junk.push({ i, x, y });
    }
    return [junk.length + x, y];
  },
};

// Node's only built-in budget for a script: vm's timeout, a watchdog that stops the script.
const ctx = vm.createContext({ x: 0, y: 0, Math });
const within = new vm.Script("[Math.min(Math.max(x, 0), 1040), Math.min(Math.max(y, 28), 600)]");
fns["within, under vm timeout 20 ms"] = (x, y) => {
  ctx.x = x;
  ctx.y = y;
  return within.runInContext(ctx, { timeout: 20 });
};
const forever = new vm.Script("for (;;) {}");
const runaway = () => forever.runInContext(ctx, { timeout: 5 });

console.log(`node ${process.version} ${os.arch()} ${os.cpus().length} cpus; heap at start ${(v8.getHeapStatistics().used_heap_size / 1e6).toFixed(1)} MB`);

console.log("\n1. Back to back, no app running: the cost of one call");
for (const [name, fn] of Object.entries(fns)) {
  await report(name, addon.run(fn, 2, 0, 1, name.includes("shared") ? out : undefined));
}

const app = new Worker(new URL("./app.mjs", import.meta.url));
await new Promise((r) => app.once("message", r));

console.log("\n2. Back to back, the app busy in its worker");
for (const [name, fn] of Object.entries(fns)) {
  await report(name, addon.run(fn, 2, 0, 1, name.includes("shared") ? out : undefined));
}

console.log(`\n3. ${SECONDS} s at 120 frames a second, 4 calls a frame, the app busy: the worst pause`);
for (const [name, fn] of Object.entries(fns)) {
  await report(name, addon.run(fn, SECONDS, 120, 4, name.includes("shared") ? out : undefined));
}

console.log("\n4. A function that never returns, under vm timeout 5 ms: how long until it is stopped");
await report("for (;;) {} (each call throws)", addon.run(runaway, 20 / 1e5, 0, 1, undefined));

app.postMessage("count");
const renders = await new Promise((r) => app.once("message", r));
console.log(`\nthe app's worker made ${renders} renders meanwhile`);
await app.terminate();
