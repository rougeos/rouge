// The desktop's edge as the bar and the column have it (src/useDesktopEdge.ts), where the arrows along the
// bar come to the column and go on from it (T1790): when the edge is given back. The compositor's side is a
// stand-in, and the clock is in the test's hands.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import * as React from "react";
import { act, create as render } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const app = fileURLToPath(new URL("..", import.meta.url));
const kit = join(app, "..", "..", "..", "kit");
// Inside the components' package (gitignored by node_modules), so `react` resolves.
mkdirSync(join(kit, "packages/components/node_modules"), { recursive: true });
const dir = mkdtempSync(join(kit, "packages/components/node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const STAND_INS = {
  "@rouge-kit/react": `export const controller = (hook) => hook;`,
  "@rouge-kit/shell-feed": `
    export const askForDesktopEdge = (width) => globalThis.edge.asked.push(width);
    export const watchDesktopArea = () => ({ now: { end: 0, backs: 0 } });
    export const watchWaitingKey = (listener) => (globalThis.edge.key = listener);`,
};
await build({
  entryPoints: [join(app, "src/useDesktopEdge.ts")],
  outfile: join(dir, "useDesktopEdge.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*"],
  plugins: [{
    name: "stand-ins",
    setup: (on) => {
      on.onResolve({ filter: /^@rouge-kit\/(react|shell-feed)$/ }, (it) => ({ path: it.path, namespace: "stand-in" }));
      on.onLoad({ filter: /.*/, namespace: "stand-in" }, (it) => ({ contents: STAND_INS[it.path], loader: "js" }));
    },
  }],
  logLevel: "error",
});

const WIDTH = 392;
globalThis.edge = { asked: [] };
const { useDesktopEdge } = await import(pathToFileURL(join(dir, "useDesktopEdge.mjs")).href);

/** The edge, which is one for the process, away again; and what was asked of the compositor since. */
function edge(t) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  let now;
  const Probe = () => { now = useDesktopEdge(); return null; };
  act(() => { render(React.createElement(Probe)); });
  act(() => now.close());
  globalThis.edge.asked.length = 0;
  const steps = [];
  const row = { step: (side) => steps.push(side), place: "3 of 3" };
  return {
    steps, row, asked: globalThis.edge.asked,
    state: () => ({ isWanted: now.isWanted, row: now.row?.place }),
    do: (name, ...given) => act(() => now[name](...given)),
    key: (place) => act(() => globalThis.edge.key(place)),
    tick: (ms) => act(() => t.mock.timers.tick(ms)),
  };
}

test("left for a menu, the edge is given back when the keyboard has gone, not before", (t) => {
  const e = edge(t);
  e.do("openFrom", e.row);
  assert.deepEqual([e.asked, e.state()], [[WIDTH], { isWanted: true, row: "3 of 3" }]);
  e.do("keyboardLeft");
  assert.deepEqual(e.asked, [WIDTH], "a menu of the column's own took it");
  e.do("leave");
  assert.deepEqual(e.asked, [WIDTH]);
  e.do("keyboardLeft");
  assert.deepEqual([e.asked, e.state()], [[WIDTH, undefined], { isWanted: false, row: undefined }]);
  e.tick(5000);
  assert.equal(e.asked.length, 2, "once");
});

test("left for a menu that never comes, it is given back all the same", (t) => {
  const e = edge(t);
  e.do("openFrom", e.row);
  e.do("leave");
  e.tick(999);
  assert.equal(e.state().isWanted, true);
  e.tick(1);
  assert.deepEqual([e.asked, e.state().isWanted], [[WIDTH, undefined], false]);
});

test("come back to at once, it stays", (t) => {
  const e = edge(t);
  e.do("openFrom", e.row);
  e.do("leave");
  e.do("openFrom", e.row);
  e.do("keyboardLeft");
  e.tick(5000);
  assert.deepEqual([e.asked, e.state()], [[WIDTH], { isWanted: true, row: "3 of 3" }]);
});

test("a key that nothing in the column took", (t) => {
  const e = edge(t);
  e.do("openFrom", e.row);
  e.do("hear", { key: "ArrowRight" });
  e.do("hear", { key: "ArrowLeft" });
  assert.deepEqual(e.steps, [1, -1]);
  e.do("goIn");
  e.do("hear", { key: "ArrowRight" });
  assert.deepEqual([e.steps.length, e.state()], [2, { isWanted: true, row: undefined }], "gone in, the arrows are the column's");
  e.do("hear", { key: "Escape" });
  assert.deepEqual([e.asked, e.state().isWanted], [[WIDTH, undefined], false]);
});

test("opened with the pointer, the arrows are the column's from the start", (t) => {
  const e = edge(t);
  e.do("toggle");
  e.do("hear", { key: "ArrowRight" });
  assert.deepEqual([e.steps, e.state()], [[], { isWanted: true, row: undefined }]);
});

test("the key that goes to what waits opens it where nothing does, once", (t) => {
  const e = edge(t);
  e.key("question");
  e.key("banner");
  assert.deepEqual([e.asked, e.state().isWanted], [[], false]);
  e.key("nothing");
  e.key("nothing");
  assert.deepEqual([e.asked, e.state()], [[WIDTH], { isWanted: true, row: undefined }]);
});
