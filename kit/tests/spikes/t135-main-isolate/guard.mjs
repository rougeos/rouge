// Throwaway spike (T135), second part: a control with no call (the machine's own pauses), the
// cost of a budget kept by V8's TerminateExecution from a watchdog thread, and how soon a function
// that never returns is stopped by it.
//
//   node guard.mjs GUARD_ADDON [SECONDS]
import { Worker } from "node:worker_threads";
import { createRequire } from "node:module";
import { PerformanceObserver } from "node:perf_hooks";

const require = createRequire(import.meta.url);
const guard = require(process.argv[2]);
const SECONDS = Number(process.argv[3] ?? 60);

const gcs = [];
new PerformanceObserver((list) => {
  for (const e of list.getEntries()) {
    gcs.push(e.duration);
  }
}).observe({ entryTypes: ["gc"] });

const fmt = (ns) => (ns / 1e3).toFixed(1);
async function report(name, d) {
  await new Promise((r) => setTimeout(r, 200));
  const s = Float64Array.from(d).sort();
  const q = (p) => s[Math.min(s.length - 1, Math.floor(p * s.length))];
  const over = (ms) => s.filter((v) => v > ms * 1e6).length;
  const g = gcs.splice(0);
  console.log(
    `${name.padEnd(40)} calls ${String(s.length).padStart(8)}  median ${fmt(q(0.5))} us  p99 ${fmt(q(0.99))} us  ` +
      `p99.9 ${fmt(q(0.999))} us  max ${fmt(s[s.length - 1])} us  >0.5ms ${over(0.5)}  >1ms ${over(1)}  >4ms ${over(4)}  ` +
      `terminations ${guard.terminations()}  main-isolate GCs ${g.length} longest ${g.reduce((m, v) => Math.max(m, v), 0).toFixed(2)} ms`,
  );
}

const W = 1440, H = 900, w = 400, h = 300;
const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), hi);
const guides = Array.from({ length: 200 }, (_, i) => (i * 37) % 1400);
const within = (x, y) => [clamp(x, 0, W - w), clamp(y, 28, H - h)];
const snap = (x, y) => {
  let best = x, d = 8;
  for (const g of guides) {
    const a = Math.abs(g - x), b = Math.abs(g - (x + w));
    if (a < d) { d = a; best = g; }
    if (b < d) { d = b; best = g - w; }
  }
  return [best, clamp(y, 28, H - h)];
};
const forever = () => {
  for (;;) {}
};

const app = new Worker(new URL("./app.mjs", import.meta.url));
await new Promise((r) => app.once("message", r));

console.log("Back to back, the app busy in its worker, budget 4 ms");
await report("within (array), guarded", guard.run(within, 2, 0, 1, 4));
console.log(`\n${SECONDS} s at 120 frames a second, 4 calls a frame, the app busy`);
await report("control: no call at all", guard.run(undefined, SECONDS, 120, 4, 4));
await report("within (array), guarded", guard.run(within, SECONDS, 120, 4, 4));
await report("snap to 200 guides, guarded", guard.run(snap, SECONDS, 120, 4, 4));
console.log("\nA function that never returns, budget 4 ms: how long until it is stopped");
await report("for (;;) {}", guard.run(forever, 20 / 1e5, 0, 1, 4));
console.log("\nAfter it, the same isolate goes on");
await report("within (array), guarded", guard.run(within, 2, 0, 1, 4));
await app.terminate();
