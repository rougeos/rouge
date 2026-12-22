// Throwaway probe for T438 (not a check): every timed run of speed.mjs's React render, in one
// process, with the major collections counted, so that a bimodal median can be traced.
//   node tests/lib/speed-probe.mjs [RUNS]
import { act, createElement as h } from "react";
import TestRenderer from "react-test-renderer";
import { PerformanceObserver } from "node:perf_hooks";

const RUNS = Number(process.argv[2] || 40);
const Row = ({ i }) => h("row", { id: `r${i}`, label: `Row ${i}` }, h("cell", { n: i }, `#${i}`), h("cell", { n: i * 2 }, String(i * 2)));
const Tree = () => h("root", null, Array.from({ length: 500 }, (_, i) => h(Row, { key: i, i })));
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
let gcs = [];
new PerformanceObserver((l) => { for (const e of l.getEntries()) gcs.push([e.detail?.kind ?? e.kind, Math.round(e.duration * 10) / 10]); }).observe({ entryTypes: ["gc"] });
function render() {
  let r;
  act(() => { r = TestRenderer.create(h(Tree)); });
  act(() => r.unmount());
}
const out = [];
for (let i = 0; i < RUNS; i++) {
  gcs = [];
  const t0 = performance.now();
  render();
  const ms = performance.now() - t0;
  await new Promise((r) => setImmediate(r));
  out.push([Math.round(ms * 10) / 10, gcs.length, Math.round(gcs.reduce((a, g) => a + g[1], 0) * 10) / 10]);
}
const ms = out.map((o) => o[0]);
const med = (a, s, n) => { const b = a.slice(s, s + n).sort((p, q) => p - q); return b[n >> 1]; };
console.log(JSON.stringify({ arch: process.arch, cpus: (await import("node:os")).cpus().length, model: (await import("node:os")).cpus()[0]?.model, as_now: med(ms, 2, 7), median_10_40: med(ms, 10, 30), min: Math.min(...ms), runs: out.map((o) => o.join("/")).join(" ") }));
