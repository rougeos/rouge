// A kept app's collection at rest (src/release.ts; T541): when its last window closes and the
// window's tree is released, one collection is asked of the worker's heap 50 ms later, unless a
// launch, a window or the process's end comes first (an action that shows no window holds it only
// while it is handled); the app's code never sees a `gc`; and where V8
// refuses the collection that gives pages back, a full one is asked, said once.
// The reconciler, the `<Window>` and the release are compiled together with esbuild and run against
// a fake native host (`globalThis.__kitHost`), as an app that runs without a window.
// No verdict rests on how fast the machine is (T705). A test waits for the state it judges
// (`until`). The first runs on the real clock and compares the times the reconciler recorded; the
// others stop the clock and move it themselves, so what must come before the collection does.
import { mock, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { runInNewContext } from "node:vm";
import { Suspense, createElement as h, use, useState } from "react";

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
/** The pictures' bytes that the host holds, by number. */
const pictures = new Set();
/** Called once, right after the next batch is sent and what the reconciler does with it. */
let afterBatch;
globalThis.__kitHost = {
  connect(f) { deliver = (m) => f(JSON.stringify(m)); },
  apply() {
    if (afterBatch) queueMicrotask(afterBatch);
    afterBatch = undefined;
  },
  request() { return "null"; },
  putBytes: (id) => pictures.add(id),
  dropBytes: (id) => pictures.delete(id),
};
process.env.KIT_RUNS_WITHOUT_WINDOW = "1";
const { render, stats, Window, collectWith, RELEASE_AFTER_MS } = await import(pathToFileURL(join(dir, "kept.mjs")).href);

/** Waits for `isSo`, a turn of the event loop at a time. The limit is only for giving up. */
const GIVE_UP_MS = 30_000;
async function until(isSo, what) {
  const end = performance.now() + GIVE_UP_MS;
  while (!isSo()) {
    assert.ok(performance.now() < end, `given up after ${GIVE_UP_MS / 1000} s waiting for ${what}`);
    await new Promise((r) => setImmediate(r));
  }
}

let setOpen;
/** What the window shows beside its page. */
let panel = null;
const App = () => {
  const [isOpen, open] = useState(true);
  setOpen = open;
  return isOpen ? h(Window, { onClose: () => open(false) }, h("view", { id: "page" }, h("text", null, "page")), panel) : null;
};

const noGc = () => {
  assert.equal(typeof globalThis.gc, "undefined", "the app's realm has no gc");
  assert.equal(runInNewContext("typeof gc"), "undefined", "nor has a context the app makes");
};

/** Commits the window's content; done once the commit is, its `<Window>` open. */
async function opened(show) {
  const { commits } = stats;
  show();
  await until(() => stats.commits > commits && stats.nodes > 0, "the window's content");
}

/** The person's close; done once the window's tree is released, its collection due by then. */
async function closed() {
  deliver({ t: "windowclosed" });
  await until(() => stats.nodes === 0, "the window's tree to be released");
}

/** Stops the clock the collection waits on, `setTimeout` and `Date`, for the rest of the test `t`. */
function stopClock(t) {
  mock.timers.enable({ apis: ["setTimeout", "Date"], now: Date.now() });
  t.after(() => mock.timers.reset());
}

test("the person's close is followed by one collection, once the tree is released", async () => {
  await opened(() => render(h(App)));
  noGc();
  const before = { ...stats };
  const closedAt = Date.now();
  deliver({ t: "windowclosed" });
  await until(() => stats.releases > before.releases, "the collection");
  assert.equal(stats.nodes, 0, "the window's tree is released");
  assert.equal(stats.releases, before.releases + 1, "one collection");
  assert.ok(stats.releaseArmedAt >= closedAt, "due from the close on");
  assert.ok(stats.lastReleaseAt - stats.releaseArmedAt >= RELEASE_AFTER_MS - 1, "after the wait, from the release");
  noGc();
});

test("it comes when the whole wait has passed, not before, and only once", async (t) => {
  stopClock(t);
  await opened(() => setOpen(true));
  const before = { ...stats };
  await closed();
  mock.timers.tick(RELEASE_AFTER_MS - 1);
  assert.equal(stats.releases, before.releases, "not yet");
  mock.timers.tick(1);
  assert.equal(stats.releases, before.releases + 1, "one collection");
  assert.equal(stats.lastReleaseAt - stats.releaseArmedAt, RELEASE_AFTER_MS);
  mock.timers.tick(20 * RELEASE_AFTER_MS);
  assert.equal(stats.releases, before.releases + 1, "and only one");
});

// React gives a removed tree's nodes back some turns after the commit that removed it. On a busy
// machine that can take longer than the collection's wait, and no commit follows it: the
// collection must still come (T731; before, it was not asked again).
test("it comes when the tree is released later than the whole wait after the close's commit", async (t) => {
  stopClock(t);
  await opened(() => setOpen(true));
  const before = { ...stats };
  let nodesThen;
  afterBatch = () => {
    nodesThen = stats.nodes;
    mock.timers.tick(20 * RELEASE_AFTER_MS);
  };
  await closed();
  assert.ok(nodesThen > 0, "the tree was still there when the wait had passed");
  assert.equal(stats.releases, before.releases, "not before the tree is released");
  mock.timers.tick(RELEASE_AFTER_MS);
  assert.equal(stats.releases, before.releases + 1, "one collection, after it");
});

// React makes the rows, finds that what follows them waits, and gives them up without a word: they
// were counted as the window's for good, and the collection never came again (T736).
test("it comes after a window in which a boundary waited", async (t) => {
  stopClock(t);
  t.after(() => { panel = null; });
  const data = new Promise(() => {});
  const Waits = () => use(data);
  panel = h(Suspense, { fallback: h("text", null, "wait") }, h("view", null, h("text", null, "row")), h(Waits));
  await opened(() => setOpen(true));
  const before = { ...stats };
  await closed();
  mock.timers.tick(RELEASE_AFTER_MS);
  assert.equal(stats.releases, before.releases + 1);
});

// No batch follows the one that takes the window's content down (T811).
test("the bytes of the window's pictures are gone with the window", async (t) => {
  stopClock(t);
  t.after(() => { panel = null; });
  panel = h("image", { image: { source: { bytes: Uint8Array.from([1]) } } });
  await opened(() => setOpen(true));
  assert.equal(pictures.size, 1);
  const before = { ...stats };
  await closed();
  assert.equal(stats.commits, before.commits + 1, "one batch, the one that takes the content down");
  assert.equal(pictures.size, 0);
  mock.timers.tick(RELEASE_AFTER_MS);
  assert.equal(stats.releases, before.releases + 1, "and the collection after them");
});

test("a launch that comes first holds it, from its arrival", async (t) => {
  stopClock(t);
  await opened(() => setOpen(true));
  const before = { ...stats };
  await closed();
  mock.timers.tick(RELEASE_AFTER_MS - 1);
  deliver({ t: "launch", kind: "activate" });
  assert.equal(stats.releasesCancelled, before.releasesCancelled + 1, "the one due is cancelled");
  mock.timers.tick(20 * RELEASE_AFTER_MS);
  assert.equal(stats.releases, before.releases, "no collection");
});

test("an action that shows no window holds it only while it is handled: one collection, after it", async (t) => {
  stopClock(t);
  await opened(() => setOpen(true));
  const before = { ...stats };
  await closed();
  mock.timers.tick(RELEASE_AFTER_MS - 1);
  deliver({ t: "launch", kind: "action", name: "echo", input: "a" });
  const handled = Date.now();
  assert.equal(stats.releasesCancelled, before.releasesCancelled + 1, "held by the action's arrival");
  mock.timers.tick(RELEASE_AFTER_MS - 1);
  assert.equal(stats.releases, before.releases, "the whole wait again after the action");
  mock.timers.tick(1);
  assert.equal(stats.releases, before.releases + 1, "and asked again once it was handled");
  assert.equal(stats.lastReleaseAt - handled, RELEASE_AFTER_MS);
  mock.timers.tick(20 * RELEASE_AFTER_MS);
  assert.equal(stats.releases, before.releases + 1, "and only one");
});

test("a window that opens first holds it", async (t) => {
  stopClock(t);
  await opened(() => setOpen(true));
  const before = { ...stats };
  await closed();
  mock.timers.tick(RELEASE_AFTER_MS - 1);
  await opened(() => setOpen(true));
  assert.equal(stats.releasesCancelled, before.releasesCancelled + 1, "the one due is cancelled");
  mock.timers.tick(20 * RELEASE_AFTER_MS);
  assert.equal(stats.releases, before.releases, "no collection while the window is open");
});

test("the process's end holds it", async (t) => {
  stopClock(t);
  const before = { ...stats };
  await closed();
  mock.timers.tick(RELEASE_AFTER_MS - 1);
  deliver({ t: "closing", reason: "quit" });
  assert.equal(stats.releasesCancelled, before.releasesCancelled + 1);
  mock.timers.tick(20 * RELEASE_AFTER_MS);
  assert.equal(stats.releases, before.releases);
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
