// The runner's speed (T252, docs/ci.md "Unjudged by speed"): a fixed workload of ours, timed the
// same way on every machine, so that a timing check can tell a slow runner from slow code. Two
// parts, each the median of seven runs after two to warm up: a pure-JavaScript loop (`jsMs`), and
// one render of a fixed React tree of 1,500 elements through React's own test renderer
// (`reactMs`), the kind of work an entry's first visit spends most of its time in. Prints one
// JSON line: {"jsMs", "reactMs", "node", "arch"}.
//
//   node tests/lib/speed.mjs        (from kit/, so that React resolves)
import { act, createElement as h } from "react";
import TestRenderer from "react-test-renderer";

const RUNS = 7;
const WARM = 2;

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

const series = {};
function median(f) {
  const t = [];
  const all = (series[f.name] = []);
  const n = Number(process.env.KIT_SPEED_SERIES || 0);
  for (let i = 0; i < Math.max(WARM + RUNS, n); i++) {
    const t0 = performance.now();
    f();
    all.push(Math.round((performance.now() - t0) * 10) / 10);
    if (i >= WARM && i < WARM + RUNS) t.push(performance.now() - t0);
  }
  t.sort((p, q) => p - q);
  return Math.round(t[RUNS >> 1] * 100) / 100;
}

const jsMs = median(loop);
const reactMs = median(render);
console.log(JSON.stringify({ jsMs, reactMs, node: process.version, arch: process.arch, ...(process.env.KIT_SPEED_SERIES ? { series } : {}) }));
