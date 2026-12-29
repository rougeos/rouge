// The runner's speed (T252, docs/ci.md "Unjudged by speed"): a fixed workload of ours, timed the
// same way on every machine, so that a timing check can tell a slow runner from slow code. Two
// parts: a pure-JavaScript loop (`jsMs`), and one render of a fixed React tree of 1,500 elements
// through React's own test renderer (`reactMs`), the kind of work an entry's first visit spends
// most of its time in. Each is the median of fifteen runs after sixteen to warm up. The render
// also gives a cold figure (`reactColdMs`): the median of its runs 3 to 9, while the engine is
// still compiling it, as the gauge read before T438. Prints one JSON line:
// {"jsMs", "reactMs", "reactColdMs", "node", "arch"}.
//
// With `--serve` it stays: warmed, it answers each line on its standard input with the median of
// three renders (`{"reactMs"}`), for a measurement that takes the runner's speed beside each thing
// it times (tests/bench/switch.py, T2600).
//
// Sixteen, not two (T438): the render takes about twelve runs to reach its steady time, each run
// faster as the engine compiles it (on the remote build machine: 14, 8, 7.5, 7, 6.3, 4.6, 3.3 ms,
// and then about 2.7, with one slower run near the twelfth), so seven runs after two sat on that
// slope, and their median was wherever the compiler happened to be. On arm64 runners that read as
// two kinds of runner (12 to 13 ms, or 18 to 20) for the same real speed. The loop is at its
// steady time from its second run. The steady figure judges arm64. On x86_64 it read a slow
// runner as faster than a first visit there found it (1.60 against Panning's 1.89), so the cold
// figure is kept beside it, and conformance judges x86_64 by the larger of the two ratios
// (tests/conformance/speed.py).
//
//   node tests/lib/speed.mjs [--serve]   (from kit/, so that React resolves)
import { act, createElement as h } from "react";
import TestRenderer from "react-test-renderer";
import { createInterface } from "node:readline";

const RUNS = 15;
const WARM = 16;

function loop() {
  // Integer hashing and array traffic: no allocation the collector would time instead.
  const a = new Uint32Array(4096);
  let x = 2166136261;
  for (let i = 0; i < 3_000_000; i++) {
    x = Math.imul(x ^ i, 16777619) >>> 0;
    a[x & 4095] += x;
  }
  return a[17];
}

const Row = ({ i }) => h("row", { id: `r${i}`, label: `Row ${i}` }, h("cell", { n: i }, `#${i}`), h("cell", { n: i * 2 }, String(i * 2)));
const Tree = () => h("root", null, Array.from({ length: 500 }, (_, i) => h(Row, { key: i, i })));

// React renders inside act() synchronously, all of it, as a test environment does.
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

function render() {
  let r;
  act(() => {
    r = TestRenderer.create(h(Tree));
  });
  if (!r.root.findAllByType("row").length) throw new Error("the reference tree did not render");
  act(() => r.unmount());
}

// Every run's time, the first ones included.
function times(f) {
  const t = [];
  for (let i = 0; i < WARM + RUNS; i++) {
    const t0 = performance.now();
    f();
    t.push(performance.now() - t0);
  }
  return t;
}

function median(t) {
  const s = [...t].sort((p, q) => p - q);
  return Math.round(s[s.length >> 1] * 100) / 100;
}

function sample(n) {
  const t = [];
  for (let i = 0; i < n; i++) {
    const t0 = performance.now();
    render();
    t.push(performance.now() - t0);
  }
  return median(t);
}

if (process.argv.includes("--serve")) {
  times(render);
  console.log("ready");
  createInterface({ input: process.stdin }).on("line", () => console.log(JSON.stringify({ reactMs: sample(3) })));
} else {
  const jsMs = median(times(loop).slice(WARM));
  const renders = times(render);
  // The cold figure is the first gauge's window: seven runs after two (T252).
  const reactColdMs = median(renders.slice(2, 9));
  const reactMs = median(renders.slice(WARM));
  console.log(JSON.stringify({ jsMs, reactMs, reactColdMs, node: process.version, arch: process.arch }));
}
