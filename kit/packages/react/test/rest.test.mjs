// An app at rest gives its empty JavaScript memory back (src/release.ts; T1086): one collection once
// it has had no work for REST_MS and the backend says that its windows have been still as long, and
// none again until it has worked and its heap has grown.
// The reconciler and the rule are compiled together with esbuild and run against a fake native host
// (`globalThis.__kitHost`), which answers the `rest` request as the test says. The clock, what the
// thread is said to have run and how large its heap is are the test's own, so no verdict rests on the
// machine (T705). The collection is a real one.
import { mock, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { performance } from "node:perf_hooks";
import { fileURLToPath, pathToFileURL } from "node:url";
import v8 from "node:v8";
import { createElement as h, useState } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
const src = (name) => JSON.stringify(fileURLToPath(new URL(`../src/${name}`, import.meta.url)));
writeFileSync(join(dir, "entry.ts"), [
  `export { render, stats } from ${src("reconciler.ts")};`,
  `export { setUnfinishedWork } from ${src("unfinishedWork.ts")};`,
  `export { GROWN_ALONE_BYTES, GROWN_BYTES, RESTING_SHARE, REST_MS } from ${src("release.ts")};`,
].join("\n"));
await build({
  entryPoints: [join(dir, "entry.ts")],
  outfile: join(dir, "rest.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

// The clock: `setTimeout` waits on it, and the monotonic one and the thread's own time follow it.
mock.timers.enable({ apis: ["setTimeout"] });
let now = 0;
/** What the app's thread is said to have run, in ms. */
let ran = 0;
performance.now = () => now;
performance.eventLoopUtilization = (since) => {
  const active = ran - (since?.active ?? 0);
  return { active, idle: now - (since ? since.active + since.idle : 0) - active, utilization: 0 };
};
/** How large the app's heap is said to be, in bytes. */
let heap = 32 * 1024 * 1024;
v8.getHeapStatistics = () => ({ total_heap_size: heap });
syncBuiltinESMExports();
/** Lets `ms` pass, a millisecond at a time: a timer reads the clock as it fires. */
function pass(ms) {
  for (let i = 0; i < ms; i++) {
    now++;
    mock.timers.tick(1);
  }
}
/** Lets what is queued run: a commit, and the turn before a collection. */
async function turns() {
  for (let i = 0; i < 5; i++) await new Promise((r) => setImmediate(r));
}

let deliver;
/** The `rest` requests not answered yet. */
const asked = [];
globalThis.__kitHost = {
  connect(f) { deliver = (m) => f(JSON.stringify(m)); },
  apply() {},
  request(json) {
    const r = JSON.parse(json);
    if (r.op === "rest") asked.push(r.req);
    return "true";
  },
};
const { render, stats, setUnfinishedWork, GROWN_ALONE_BYTES, GROWN_BYTES, RESTING_SHARE, REST_MS } = await import(pathToFileURL(join(dir, "rest.mjs")).href);

let setLabel;
const App = () => {
  const [label, set] = useState("");
  setLabel = set;
  return h("view", { id: "page", onPress() {} }, h("text", null, label));
};

/** Makes the heap grow by more than a second collection asks, and the app work once. */
let count = 0;
async function work(bytes = GROWN_BYTES) {
  heap += bytes;
  setLabel(`${++count}`);
  await turns();
}
/** The backend's answer to the one request there is. */
async function answer(quiet) {
  assert.equal(asked.length, 1, "asked once");
  deliver({ t: "rest", req: asked.pop(), quiet });
}
/** The app rests, and the backend says that somebody was at its windows just before. */
async function restsOnce(what) {
  const { rests } = stats;
  pass(REST_MS);
  await answer(REST_MS);
  await turns();
  assert.equal(stats.rests, rests + 1, what);
}

test("an app that has worked and rests is collected once, when the whole rest has passed", async () => {
  render(h(App));
  await turns();
  pass(REST_MS - 1);
  assert.deepEqual(asked, [], "not yet");
  pass(1);
  assert.equal(stats.rests, 0, "not before the backend has answered");
  await answer(REST_MS);
  assert.equal(stats.rests, 0, "nor before what is queued has run");
  await turns();
  assert.equal(stats.rests, 1);
  pass(10 * REST_MS);
  await turns();
  assert.deepEqual(asked, [], "and is not asked again");
  assert.equal(stats.rests, 1);
});

test("work that leaves almost nothing, as a clock's minute, brings no second one", async () => {
  const { rests } = stats;
  setLabel("12:01");
  await turns();
  pass(4 * REST_MS);
  assert.deepEqual(asked, [], "the backend is not woken for it");
  assert.equal(stats.rests, rests);
  await work();
  await restsOnce("once the heap has grown, it comes");
});

test("what an app does with nobody there, its clock's drawing, has to add more", async () => {
  const { rests } = stats;
  await work();
  pass(REST_MS);
  await answer(undefined);
  await turns();
  assert.equal(stats.rests, rests, "nobody ever");
  pass(4 * REST_MS);
  assert.deepEqual(asked, [], "nor is it asked again before it works");
  await work(0);
  pass(REST_MS);
  await answer(100 * REST_MS);
  await turns();
  assert.equal(stats.rests, rests, "nobody since the last collection");
  await work(GROWN_ALONE_BYTES - GROWN_BYTES);
  pass(REST_MS);
  await answer(100 * REST_MS);
  await turns();
  assert.equal(stats.rests, rests + 1, "once it has added that much");
});

test("an event begins the rest again, one that no handler hears too", async () => {
  await work();
  pass(REST_MS - 1);
  deliver({ t: "focus", id: 999, on: true });
  pass(REST_MS - 1);
  assert.deepEqual(asked, []);
  pass(1);
  await answer(REST_MS);
  await turns();
});

test("a commit begins it again: an app that commits every second is never at rest", async () => {
  await work();
  const { rests } = stats;
  for (let s = 0; s < 3 * REST_MS / 1000; s++) {
    setLabel(`second ${s}`);
    await turns();
    pass(1000);
  }
  assert.deepEqual(asked, []);
  assert.equal(stats.rests, rests);
  await restsOnce("once it stops");
});

test("a person or a motion at the windows holds it, for as long as is left", async () => {
  await work();
  const { rests } = stats;
  pass(REST_MS);
  await answer(1000);
  await turns();
  assert.equal(stats.rests, rests);
  pass(REST_MS - 1001);
  assert.deepEqual(asked, [], "not before the windows can have been still for the whole rest");
  pass(1);
  await answer(REST_MS);
  await turns();
  assert.equal(stats.rests, rests + 1);
});

test("an event that waits behind the answer gives it up", async () => {
  await work();
  const { rests } = stats;
  pass(REST_MS);
  const [req] = asked;
  await answer(REST_MS);
  deliver({ t: "press", id: 1 });
  await turns();
  assert.equal(stats.rests, rests);
  pass(REST_MS);
  assert.equal(asked.length, 1, "asked again after a rest of its own");
  deliver({ t: "rest", req, quiet: REST_MS });
  await turns();
  assert.equal(stats.rests, rests, "an answer to an earlier question counts for nothing");
  await answer(REST_MS);
  await turns();
  assert.equal(stats.rests, rests + 1);
});

test("no collection while the app says that work is under way", async () => {
  setUnfinishedWork({ summary: "Copying", onQuitRequest() {} });
  await work();
  pass(3 * REST_MS);
  assert.deepEqual(asked, []);
  setUnfinishedWork(undefined);
  await restsOnce("after it");
});

test("a thread that computes without a commit is at work", async () => {
  await work();
  const { rests } = stats;
  // One computation as long as the rest, then a timer that works a little each second.
  pass(REST_MS - 1);
  ran += REST_MS / 2;
  pass(1);
  assert.deepEqual(asked, []);
  for (let s = 0; s < 3 * REST_MS / 1000; s++) {
    ran += 1000 * RESTING_SHARE * 3;
    pass(1000);
  }
  assert.deepEqual(asked, []);
  assert.equal(stats.rests, rests);
  // What is left of the rest it was last judged in, and one of nothing but a look each second.
  pass(REST_MS);
  for (let s = 0; asked.length === 0 && s < 2 * REST_MS / 1000; s++) {
    ran += 1000 * RESTING_SHARE / 3;
    pass(1000);
  }
  await answer(REST_MS);
  await turns();
  assert.equal(stats.rests, rests + 1);
});

test("none once the process is about to end", async () => {
  await work();
  deliver({ t: "closing", reason: "quit" });
  pass(3 * REST_MS);
  assert.deepEqual(asked, []);
});
