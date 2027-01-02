// The tap of a swipe that arms (back-swipe/useSwipe.ts, T973): how often it is asked for, and that
// it goes in the batch that shows the swipe armed. The hook runs on the reconciler, compiled with
// esbuild, against a fake native host that keeps each batch: no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { join } from "node:path";
import { createElement as h } from "react";

// Inside the package (gitignored by node_modules), so `react` resolves from node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
const reconciler = fileURLToPath(new URL("../../../packages/react/src/reconciler.ts", import.meta.url));
const hook = fileURLToPath(new URL("../back-swipe/useSwipe.ts", import.meta.url));
await build({
  stdin: { contents: `export * from ${JSON.stringify(reconciler)}; export * from ${JSON.stringify(hook)};`, resolveDir: dir },
  outfile: join(dir, "swipe.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  // Only the bare name: its other paths stay the package's.
  plugins: [{ name: "reconciler", setup: (b) => b.onResolve({ filter: /^@rouge-kit\/react$/ }, () => ({ path: reconciler })) }],
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const batches = [];
globalThis.__kitHost = {
  connect() {},
  apply(json) { batches.push(JSON.parse(json)); },
  request() { return "null"; },
  dropBytes() {},
};
const { render, useSwipe, tapOnSwipeArm } = await import(pathToFileURL(join(dir, "swipe.mjs")).href);

const VALUES = { distance: 120, quickDistance: 40, quickSpeed: 600 };
let swiped;
const pill = { current: null };
const ends = [];

function Page() {
  swiped = useSwipe(VALUES, (way, hasCounted) => ends.push(hasCounted), () => tapOnSwipeArm(pill.current));
  // The pill's color stands here as a width.
  return h("view", { ref: pill, style: { w: swiped.swipe.isArmed ? 2 : 1, h: 1 } });
}

const rest = () => new Promise((resolve) => setTimeout(resolve, 20));
render(h(Page));
await rest();

/** One stroke to the right: the travel at each move, then the lift. Says what was asked for. */
async function stroke(travels, { end = "end", speed = 0, y = 0 } = {}) {
  const from = batches.length;
  ends.length = 0;
  swiped.onSwipe({ phase: "begin", x: 0, y: 0, speed: 0 });
  for (const x of travels) {
    swiped.onSwipe({ phase: "move", x, y, speed: 0 });
    await rest();
  }
  swiped.onSwipe({ phase: end, x: travels.at(-1), y, speed });
  await rest();
  const made = batches.slice(from);
  const tapped = made.filter((b) => b.ops.some((op) => op[0] === "hp"));
  for (const b of tapped) {
    assert.ok(b.ops.some((op) => op[0] === "u" && op[2].style?.w === 2), "the batch that taps shows it armed");
  }
  return { taps: tapped.length, hasCounted: ends[0] };
}

test("slow past the line: one tap", async () => {
  assert.deepEqual(await stroke([30, 80, 119]), { taps: 0, hasCounted: false });
  assert.deepEqual(await stroke([30, 80, 120, 150, 200]), { taps: 1, hasCounted: true });
});

test("quick and short: it counts, with no tap", async () => {
  assert.deepEqual(await stroke([20, 60], { speed: 900 }), { taps: 0, hasCounted: true });
});

test("trembling at the line: one tap", async () => {
  assert.deepEqual(await stroke([119, 121, 118, 120, 101, 122, 100, 121]), { taps: 1, hasCounted: true });
});

test("back past the line and again: two taps, none for going back", async () => {
  assert.deepEqual(await stroke([130, 99]), { taps: 1, hasCounted: false });
  assert.deepEqual(await stroke([130, 99, 130]), { taps: 2, hasCounted: true });
});

test("slanting out and back over the line, with no way back: one tap", async () => {
  const from = batches.length;
  swiped.onSwipe({ phase: "begin", x: 0, y: 0, speed: 0 });
  for (const y of [0, 80, 0]) {
    swiped.onSwipe({ phase: "move", x: 130, y, speed: 0 });
    await rest();
  }
  swiped.onSwipe({ phase: "cancel", x: 130, y: 0, speed: 0 });
  await rest();
  assert.equal(batches.slice(from).flatMap((b) => b.ops).filter((op) => op[0] === "hp").length, 1);
});

test("cancelled: no more than it had", async () => {
  assert.deepEqual(await stroke([60], { end: "cancel" }), { taps: 0, hasCounted: false });
  assert.deepEqual(await stroke([150], { end: "cancel" }), { taps: 1, hasCounted: false });
});

test("more up and down than sideways: no tap", async () => {
  assert.deepEqual(await stroke([60, 150], { y: 400 }), { taps: 0, hasCounted: false });
});

test("armed and lifted before it is drawn: no tap", async () => {
  const from = batches.length;
  swiped.onSwipe({ phase: "begin", x: 0, y: 0, speed: 0 });
  swiped.onSwipe({ phase: "move", x: 200, y: 0, speed: 0 });
  swiped.onSwipe({ phase: "end", x: 200, y: 0, speed: 900 });
  await rest();
  assert.equal(batches.slice(from).flatMap((b) => b.ops).filter((op) => op[0] === "hp").length, 0);
});
