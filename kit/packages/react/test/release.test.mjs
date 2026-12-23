// A kept app's collection at rest (src/release.ts; T541): when its last window closes and the
// window's tree is released, one collection is asked of the worker's heap 50 ms later, unless a
// launch, a window or the process's end comes first (an action that shows no window holds it only
// while it is handled); the app's code never sees a `gc`; and where V8
// refuses the collection that gives pages back, a full one is asked, said once.
// The reconciler, the `<Window>` and the release are compiled together with esbuild and run against
// a fake native host (`globalThis.__kitHost`), as an app that runs without a window. The clock is
// the test's own: the wait passes when a test says so, however busy the machine is (T731).
import { mock, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { runInNewContext } from "node:vm";
import { createElement as h, useState } from "react";

// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
const src = (name) => JSON.stringify(fileURLToPath(new URL(`../src/${name}`, import.meta.url)));
writeFileSync(join(dir, "entry.ts"), [
  `export { render, stats } from ${src("reconciler.ts")};`,
  `export { Window } from ${src("window.tsx")};`,
  `export { collectWith, RELEASE_AFTER_MS } from ${src("release.ts")};`,
].join("\n"));
await build({
  entryPoints: [join(dir, "entry.ts")],
  outfile: join(dir, "kept.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

let deliver;
globalThis.__kitHost = {
  connect(f) { deliver = (m) => f(JSON.stringify(m)); },
  apply() {},
  request() { return "null"; },
  dropBytes() {},
};
process.env.KIT_RUNS_WITHOUT_WINDOW = "1";
const { render, stats, Window, collectWith, RELEASE_AFTER_MS } = await import(pathToFileURL(join(dir, "kept.mjs")).href);

// Mocked once React is loaded: it keeps the timers it was loaded with, the release takes these.
mock.timers.enable({ apis: ["setTimeout", "Date"] });
const pass = (ms) => mock.timers.tick(ms);
// A commit and its passive effects: turns of the event loop, in which no time passes.
const settle = async () => {
  for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
};
// Long past the release's wait: a collection still due, or a second one, would have come.
const LONG = RELEASE_AFTER_MS * 10;

let setOpen;
const App = () => {
  const [isOpen, open] = useState(true);
  setOpen = open;
  return isOpen ? h(Window, { onClose: () => open(false) }, h("view", { id: "page" }, h("text", null, "page"))) : null;
};

const noGc = () => {
  assert.equal(typeof globalThis.gc, "undefined", "the app's realm has no gc");
  assert.equal(runInNewContext("typeof gc"), "undefined", "nor has a context the app makes");
};

test("the person's close is followed by one collection, once the tree is released", async () => {
  render(h(App));
  await settle();
  noGc();
  const before = { ...stats };
  deliver({ t: "windowclosed" });
  await settle();
  assert.equal(stats.nodes, 0, "the window's tree is released");
  pass(RELEASE_AFTER_MS - 1);
  assert.equal(stats.releases, before.releases, "not yet");
  pass(1);
  assert.equal(stats.releases, before.releases + 1, "one collection");
  assert.equal(stats.lastReleaseAt - stats.releaseArmedAt, RELEASE_AFTER_MS, "after the wait, from the release");
  noGc();
  pass(LONG);
  assert.equal(stats.releases, before.releases + 1, "and only one");
});

test("a launch that comes first holds it, from its arrival", async () => {
  setOpen(true);
  await settle();
  const before = { ...stats };
  deliver({ t: "windowclosed" });
  await settle();
  pass(RELEASE_AFTER_MS - 1);
  deliver({ t: "launch", kind: "activate" });
  pass(LONG);
  assert.equal(stats.releases, before.releases, "no collection");
  assert.equal(stats.releasesCancelled, before.releasesCancelled + 1, "the one due is cancelled");
});

test("an action that shows no window holds it only while it is handled: one collection, after it", async () => {
  setOpen(true);
  await settle();
  const before = { ...stats };
  deliver({ t: "windowclosed" });
  await settle();
  pass(RELEASE_AFTER_MS - 1);
  deliver({ t: "launch", kind: "action", name: "echo", input: "a" });
  assert.equal(stats.releasesCancelled, before.releasesCancelled + 1, "held by the action's arrival");
  pass(RELEASE_AFTER_MS - 1);
  assert.equal(stats.releases, before.releases, "the whole wait after the action");
  pass(LONG);
  assert.equal(stats.releases, before.releases + 1, "and asked again once it was handled");
});

test("a window that opens first holds it", async () => {
  setOpen(true);
  await settle();
  const before = { ...stats };
  deliver({ t: "windowclosed" });
  await settle();
  pass(RELEASE_AFTER_MS - 1);
  setOpen(true);
  await settle();
  pass(LONG);
  assert.equal(stats.releases, before.releases, "no collection while the window is open");
  assert.equal(stats.releasesCancelled, before.releasesCancelled + 1);
});

test("the process's end holds it", async () => {
  const before = { ...stats };
  deliver({ t: "windowclosed" });
  await settle();
  pass(RELEASE_AFTER_MS - 1);
  deliver({ t: "closing", reason: "quit" });
  pass(LONG);
  assert.equal(stats.releases, before.releases);
  assert.equal(stats.releasesCancelled, before.releasesCancelled + 1);
});

test("where the last-resort collection is refused, a full one is asked, said once", () => {
  const asked = [];
  const said = [];
  const refusing = (options) => {
    asked.push(options);
    if (options.flavor) throw new TypeError(`unknown flavor ${options.flavor}`);
  };
  collectWith(refusing, (line) => said.push(line));
  collectWith(refusing, (line) => said.push(line));
  assert.deepEqual(asked.map((o) => [o.type, o.flavor ?? "regular"]),
    [["major", "last-resort"], ["major", "regular"], ["major", "last-resort"], ["major", "regular"]]);
  assert.equal(said.length, 1);
  assert.match(said[0], /last-resort collection was refused/);
});
