// `instantly` lands one commit at once; the next ordinary commit moves again (src/reconciler.ts,
// "motion"; T291). The faults this guards: an `instantly` commit that changed nothing sent no
// batch, and its "land at once" stayed pending for the next batch, so the next motion jumped; and an
// ordinary change in one batch with an `instantly` one landed at once as well (T2394).
// The reconciler is compiled with esbuild and runs against a fake native host
// (`globalThis.__kitHost`) that keeps each batch it is given: no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useState } from "react";
import { settled, useSettled } from "./commits.mjs";

// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/reconciler.ts", import.meta.url))],
  outfile: join(dir, "reconciler.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

// The fake host: every batch it is given, parsed.
const batches = [];
let send;
globalThis.__kitHost = {
  connect(cb) { send = cb; },
  apply(json) { batches.push(JSON.parse(json)); },
  request() { return "null"; },
  dropBytes() {},
};
const { render, atRest, instantly } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);

const last = () => batches.at(-1);

// A box whose place is state, and a counter that changes nothing drawn (as a page that steps a
// value no element shows).
let setX, setY, setTick, onPress;
function Page() {
  const [x, sx] = useState(0);
  const [y, sy] = useState(0);
  const [, st] = useState(0);
  setX = sx;
  setY = sy;
  setTick = st;
  useSettled();
  return h("view", { onPress: () => onPress() },
    h("view", { style: { abs: [x, 0], w: 10, h: 10 } }),
    h("view", { style: { abs: [0, y], w: 10, h: 10 } }));
}

test("an ordinary commit after an instantly() commit that changed nothing is animated", async () => {
  await settled(() => render(h(Page)));
  assert.equal(last()?.animate, false, "the first batch lands at once");

  await settled(() => setX(10));
  assert.equal(last().animate, true, "an ordinary change is animated");

  await settled(() => instantly(() => setX(20)));
  assert.equal(last().animate, false, "an instantly() change lands at once");

  const count = batches.length;
  await settled(() => instantly(() => setTick((n) => n + 1)));
  assert.equal(batches.length, count, "a commit that changes nothing sends no batch");

  await settled(() => setX(30));
  assert.ok(batches.length > count, "the move is sent");
  assert.equal(last().animate, true, "the move after the empty instantly() commit is animated");
});

// What a batch does, in order: `x moves`, `y lands`.
const said = (batch) => {
  let moves = batch.animate;
  return batch.ops.flatMap(([op, a, changes]) => {
    if (op === "an") moves = a;
    const at = op === "u" && changes.style?.abs;
    return at ? [`${at[0] ? "x" : "y"} ${moves ? "moves" : "lands"}`] : [];
  });
};

test("an ordinary change and an instantly() one keep their own mark, in either order", async () => {
  await settled(() => instantly(() => { setX(0); setY(0); }));
  const pageId = batches[0].ops.find(([op, parent]) => op === "a" && parent === 0)[2];
  let n = 0;
  const cases = {
    "ordinary first": [() => { setX(++n); instantly(() => setY(n)); }, ["x moves", "y lands"]],
    "ordinary last": [() => { instantly(() => setY(++n)); setX(n); }, ["y lands", "x moves"]],
  };
  for (const [name, [change, expected]] of Object.entries(cases)) {
    const from = batches.length;
    await settled(change);
    await settled(() => setTick((t) => t + 1));
    assert.deepEqual(batches.slice(from).flatMap(said), expected, `${name}, outside an event`);
    // A press commits both in its own task: one batch, which one frame draws.
    const pressed = batches.length;
    onPress = change;
    await settled(() => send(JSON.stringify({ t: "press", id: pageId })));
    assert.equal(batches.length, pressed + 1, `${name}, in a press: one batch`);
    assert.deepEqual(said(last()), expected, `${name}, in a press`);
  }
});

test("atRest() lands its own change and says that all else ends, once, also when it changes nothing", async () => {
  await settled(() => setX(1));
  assert.ok(last().ops.every(([op]) => op !== "rs"), "an ordinary change says nothing of it");

  let from = batches.length;
  await settled(() => atRest(() => setX(2)));
  assert.equal(batches.length, from + 1, "one batch");
  assert.deepEqual(said(last()), ["x lands"]);
  assert.deepEqual(last().ops.at(-1), ["rs"], "after its change");

  from = batches.length;
  await settled(() => atRest(() => setTick((n) => n + 1)));
  assert.deepEqual(batches.slice(from).map((b) => b.ops), [[["rs"]]], "with nothing changed it is sent alone");

  from = batches.length;
  await settled(() => setX(3));
  assert.deepEqual(batches.slice(from).flatMap(said), ["x moves"], "what comes after it moves");
  assert.ok(batches.slice(from).every((b) => b.ops.every(([op]) => op !== "rs")));
});
