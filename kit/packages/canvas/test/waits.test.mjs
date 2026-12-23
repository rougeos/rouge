// A wait of the control server that runs out says so (node/control/waits.mjs, T419): the helper,
// and the server's own waits over a stand-in for the window, the app and Vite's watcher.
import { test } from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { mkdtempSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { waits } from "../node/control/waits.mjs";
import { stage } from "../node/control/stage.mjs";
import { updates } from "../node/control/updates.mjs";

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** The helper with its lines kept, not printed: a line printed here would be counted in the job. */
function kept() {
  const lines = [];
  return { lines, ...waits({ say: (l) => lines.push(l) }) };
}

test("a wait that ends in time gives what it waited for and says nothing", async () => {
  const w = kept();
  let n = 0;
  assert.equal(await w.waitUntil("x.count", () => (++n === 3 ? "third" : 0), { ms: 1000, every: 1, why: () => "" }), "third");
  assert.deepEqual([w.lines, w.takeWaits()], [[], []]);
});

test("a wait that runs out says so, in the log and in the next answer only", async () => {
  const w = kept();
  assert.equal(await w.waitUntil("x.never", () => false, { ms: 30, every: 5, why: () => "it never came" }), undefined);
  assert.match(w.lines.join("\n"), /^WAIT x\.never \d+ ms: it never came$/);
  const [ran, ...more] = w.takeWaits();
  assert.deepEqual([ran.name, ran.why, ran.ms >= 30, more.length], ["x.never", "it never came", true, 0]);
  assert.deepEqual(w.takeWaits(), []);
});

test("a wait whose failure is always a fault is an error", async () => {
  const w = kept();
  await assert.rejects(w.waitUntil("x.fault", () => false, { ms: 10, every: 5, isFault: true, why: () => "no size" }), /^Error: no size$/);
  assert.deepEqual([w.lines, w.takeWaits()], [["no size"], []]);
});

test("a window that is not at rest in time says so", async () => {
  const w = kept();
  const ins = { call: async (req) => { if (req.op === "idle") throw new Error(`idle: not at rest in ${req.timeout} s`); } };
  assert.equal(await w.atRest("x.idle", ins, 2), false);
  assert.match(w.lines[0], /^WAIT x\.idle \d+ ms: idle: not at rest in 2 s$/);
  assert.equal(await w.atRest("x.idle", { call: async () => ({}) }), true);
  assert.equal(w.lines.length, 1);
});

test("a device scale the window does not take is an error, as a size is", async () => {
  const w = kept();
  const ins = { call: async () => ({ scale: 1, window: [800, 600] }) };
  const cx = { ins, mode: "agent", app: () => ({}), settle: async () => {}, ...w };
  await assert.rejects(stage(cx).setScale(2), /did not take the device scale 2 within 3000 ms: it is 1/);
});

/** The server's updates over one real file and a watcher that reports what it is told to. */
function updatesOver(t) {
  const dir = mkdtempSync(join(tmpdir(), "canvas-waits-"));
  const file = join(dir, "part.tsx");
  writeFileSync(file, "1");
  const w = kept();
  const watcher = new EventEmitter();
  const graph = { fileToModulesMap: new Map([[file, new Set()]]), getModulesByFile: () => [], invalidateModule() {} };
  // Every change that reaches Vite refreshes React.
  globalThis.__scheduleRefresh = () => {};
  const old = globalThis.__kitCanvasApp;
  globalThis.__kitCanvasApp = { commits: () => 1, info: () => ({ loaded: true, files: [], version: 0 }) };
  t.after(() => { globalThis.__kitCanvasApp = old; delete globalThis.__scheduleRefresh; rmSync(dir, { recursive: true, force: true }); });
  const u = updates({
    vite: { watcher }, env: { moduleGraph: graph, transformRequest: async () => {} }, folders: [dir],
    ins: { call: async () => ({}) }, app: () => globalThis.__kitCanvasApp, rest: 3, ...w,
  });
  watcher.on("change", () => globalThis.__scheduleRefresh());
  return { ...u, ...w, file, watcher };
}

test("a second save too close to the first for the watcher to report is told to Vite, not waited for", async (t) => {
  const { sync, file, watcher, lines } = updatesOver(t);
  await sync();
  await sleep(20);
  writeFileSync(file, "22");
  watcher.emit("change", file);
  assert.equal((await sync()).missed.length, 0);
  writeFileSync(file, "333"); // within 50 ms of the report: the watcher says nothing
  const r = await sync();
  assert.equal(r.missed.length, 1);
  assert.ok(r.ms < 1000, `${r.ms} ms`);
  assert.deepEqual(lines, []);
});

test("a save the watcher does not report is told to Vite after 3 s, and the wait says so", async (t) => {
  const { sync, file, lines } = updatesOver(t);
  await sync();
  const later = new Date(Date.now() + 5000);
  utimesSync(file, later, later);
  const r = await sync();
  assert.equal(r.missed.length, 1);
  assert.match(lines.join("\n"), /^WAIT canvas\.watcher 3\d\d\d ms: the watcher did not report .*part\.tsx$/);
});
