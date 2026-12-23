import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement as h, useLayoutEffect } from "react";
import { act, create } from "react-test-renderer";
import { TransferMeter, isMeasuringRate } from "../src/transferProgress.ts";
import { TransferQueue } from "../src/transferQueue.ts";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-transfer-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "views.mjs");
await build({
  entryPoints: [join(app, "src/useTransfers.ts")],
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const { useTransfers, transferReadings } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

function fixture(t) {
  let now = 0;
  const calls = [];
  const queue = new TransferQueue((request, options) => {
    const work = Promise.withResolvers();
    calls.push({
      signal: options.signal,
      write(completedBytes, totalBytes = 1000, phase = "copying") {
        options.onProgress({ phase, completedBytes, totalBytes });
      },
      finish: work.resolve,
    });
    return work.promise;
  }, () => now);
  const snapshot = t.mock.method(queue, "snapshot");
  const subscribe = t.mock.method(queue, "subscribe");
  const observe = t.mock.method(TransferMeter.prototype, "observe");
  const timers = new Set();
  t.mock.method(globalThis, "setInterval", (fn, ms) => {
    assert.equal(ms, 100);
    timers.add(fn);
    return fn;
  });
  t.mock.method(globalThis, "clearInterval", fn => timers.delete(fn));
  const views = {};
  function View({ name, group }) {
    const state = useTransfers(queue, group);
    useLayoutEffect(() => { views[name] = state; });
    return null;
  }
  let tree;
  t.after(async () => {
    await act(() => tree?.unmount());
    assert.equal(timers.size, 0);
  });
  return {
    queue, calls, views, timers,
    snapshots: () => snapshot.mock.callCount(),
    subscriptions: () => subscribe.mock.callCount(),
    observations: () => observe.mock.callCount(),
    start(name, operation = "copy") {
      return queue.enqueue({ name, operation, source: "From", destination: "To" }, {
        sourceParent: Uint8Array.of(1), item: Uint8Array.of(2), destinationParent: Uint8Array.of(3),
      });
    },
    at(ms) { now = ms; },
    tick(ms) {
      now = ms;
      for (const tick of [...timers]) tick();
    },
    show(groups) {
      const elements = Object.entries(groups).map(([name, group]) => h(View, { name, group, key: name }));
      return act(() => {
        if (tree) tree.update(elements);
        else tree = create(elements);
      });
    },
  };
}

test("the summary, group and pop-outs share one rate per transfer through a change of groups", async t => {
  const f = fixture(t);
  const a = f.start("a");
  const b = f.start("b");
  const { calls: [left, right], views } = f;
  const groups = { all: undefined, together: { except: new Set([b]) }, single: { only: b }, other: { only: b } };
  await f.show(groups);
  assert.equal(f.timers.size, 0);
  await act(() => { left.write(0); right.write(0); });
  assert.equal(f.timers.size, 1);
  await act(() => { f.at(950); left.write(95); right.write(190); });
  await act(() => f.tick(1050));
  assert.equal(views.all.bytesPerSecond, undefined);
  assert.equal(views.all.isMeasuring, true);
  await act(() => { f.at(1100); left.write(110); });
  assert.equal(views.together.bytesPerSecond, 100);
  assert.equal(views.all.bytesPerSecond, undefined);
  await act(() => right.write(220));
  assert.equal(views.single.bytesPerSecond, 200);
  assert.equal(views.all.bytesPerSecond, 300);
  assert.equal(views.all.isMeasuring, false);
  assert.equal(views.all.transfers[1], views.single.transfers[0]);
  assert.equal(views.single.transfers[0], views.other.transfers[0]);
  const before = { ...views };
  const count = f.snapshots();
  await f.show(groups);
  for (const name in views) assert.equal(views[name], before[name]);
  await f.show({ all: undefined, together: { except: new Set([a]) }, single: { only: a } });
  assert.equal(views.single.bytesPerSecond, 100);
  assert.equal(views.together.bytesPerSecond, 200);
  assert.equal(views.all.bytesPerSecond, 300);
  assert.equal(f.snapshots(), count);
  assert.equal(f.subscriptions(), 1);
  await act(() => f.tick(3100));
  assert.equal(views.all.bytesPerSecond, 0);
  assert.equal(views.together.isMeasuring, false);
  assert.equal(f.timers.size, 0);
  await act(() => { f.at(3200); left.write(1000); });
  assert.equal(views.single.transfers[0].fraction, 1);
  assert.ok(views.single.bytesPerSecond > 0);
  await act(() => left.write(1000, 1000, "finalizing"));
  assert.equal(views.single.bytesPerSecond, undefined);
  assert.equal(views.single.isMeasuring, false);
  assert.equal(views.all.bytesPerSecond, 0);
  assert.equal(f.timers.size, 0);
});

test("empty copies and same-volume moves need no measuring label or clock", async t => {
  const f = fixture(t);
  const empty = f.start("empty");
  f.start("slow");
  const { calls, views } = f;
  await f.show({ all: undefined, one: { only: empty } });
  await act(() => { calls[0].write(0, 0); calls[1].write(0); });
  assert.equal(views.one.isMeasuring, false);
  assert.equal(isMeasuringRate(views.one.transfers[0]), false);
  assert.equal(views.all.isMeasuring, true);
  await act(() => { f.at(1200); calls[1].write(12); });
  assert.equal(views.all.bytesPerSecond, 10);
  assert.equal(views.one.bytesPerSecond, undefined);
  await act(async () => calls[1].finish({ kind: "copied", completedBytes: 12, isShared: false }));
  await act(() => { f.start("rename", "move"); });
  assert.equal(views.all.transfers.at(-1).phase, "renaming");
  assert.equal(views.all.isMeasuring, false);
  assert.equal(views.all.bytesPerSecond, undefined);
  assert.equal(f.timers.size, 0);
});

test("no polling outside a displayed group or after close, and a remount reads the running job", async t => {
  const f = fixture(t);
  const a = f.start("a");
  const { calls: [job], views } = f;
  await f.show({ all: undefined });
  await act(() => { job.write(0); f.at(1200); job.write(12); });
  assert.equal(views.all.bytesPerSecond, 10);
  await f.show({ all: { except: new Set([a]) } });
  assert.deepEqual(views.all.transfers, []);
  assert.equal(f.timers.size, 0);
  f.at(3300);
  await f.show({ all: { only: a } });
  assert.equal(views.all.bytesPerSecond, 0);
  await act(() => job.write(22));
  assert.equal(f.timers.size, 1);
  await f.show({});
  assert.equal(f.timers.size, 0);
  assert.equal(job.signal.aborted, false);
  const count = f.snapshots();
  f.at(4500);
  job.write(30);
  assert.equal(f.snapshots(), count);
  await f.show({ all: undefined });
  assert.equal(views.all.transfers[0].completedBytes, 30);
  assert.equal(f.subscriptions(), 2);
  assert.equal(f.timers.size, 1);
  await act(() => f.queue.end());
  assert.equal(views.all.quit.phase, "ended");
  assert.equal(f.timers.size, 0);
});

test("conflict edits stay in one view and the attempt remains valid for the queue", async t => {
  const f = fixture(t);
  const id = f.start("report");
  const { calls, views } = f;
  await f.show({ summary: undefined, separate: { only: id } });
  await act(async () => calls[0].finish({ kind: "exists", sizes: { incoming: 10, existing: 20 } }));
  const [summary] = views.summary.transfers;
  const [separate] = views.separate.transfers;
  assert.notEqual(summary, separate);
  assert.equal(summary.result, separate.result);
  assert.equal(Reflect.set(separate, "targetName", "different"), true);
  assert.equal(summary.targetName, "report");
  assert.equal(f.queue.snapshot().transfers[0].targetName, "report");
  await act(() => f.queue.propose(separate.conflict, "different"));
  const choice = views.summary.transfers[0].conflict;
  assert.equal(choice, views.separate.transfers[0].conflict);
  assert.deepEqual(choice.proposal, { key: "different", label: "different" });
  await act(() => f.queue.keepBoth(choice));
  assert.equal(views.summary.transfers[0].attempt, 2);
  assert.equal(views.summary.transfers[0].targetName, "different");
  assert.equal(Reflect.set(views.summary.transfers[0], "completedBytes", 99), false);
  assert.equal(views.separate.transfers[0].completedBytes, 0);
});

test("a shared proposal survives regrouping and closing every view without a timer", async t => {
  const f = fixture(t);
  const id = f.start("report", "move");
  const { queue, calls, views } = f;
  await f.show({ group: undefined });
  await act(async () => calls[0].finish({ kind: "exists" }));
  await act(() => queue.propose(views.group.transfers[0].conflict, "A"));
  const previous = views.group.transfers[0].conflict;
  await f.show({ group: { except: new Set([id]) }, separate: { only: id } });
  assert.equal(views.group.transfers.length, 0);
  assert.equal(views.separate.transfers[0].conflict, previous);
  await act(() => queue.propose(previous, "B"));
  const current = views.separate.transfers[0].conflict;
  await f.show({});
  queue.keepBoth(previous);
  await f.show({ group: undefined, summary: undefined });
  assert.equal(views.group.transfers[0].conflict, current);
  assert.equal(views.summary.transfers[0].conflict, current);
  await act(() => {
    queue.keepBoth(views.summary.transfers[0].conflict);
    queue.keepBoth(views.group.transfers[0].conflict);
  });
  assert.equal(calls.length, 2);
  assert.equal(views.group.transfers[0].targetName, "B");
  assert.equal(views.group.transfers[0].conflict, undefined);
  assert.equal(f.timers.size, 0);
});

test("failed readers and a dismissal inside a clock tick leave the latest status for other readers", async t => {
  const f = fixture(t);
  const a = f.start("a");
  f.start("b");
  const [done, running] = f.calls;
  await done.finish({ kind: "copied", completedBytes: 20, isShared: false });
  const source = transferReadings(f.queue);
  const error = new Error("first reader failed");
  const report = t.mock.method(console, "error", () => {});
  const leave = source.subscribe({}, () => { throw error; });
  const dismiss = source.subscribe({}, () => {
    const { transfers, bytesPerSecond } = source.get();
    const completed = transfers.find(row => row.id === a);
    if (bytesPerSecond === 0 && completed) f.queue.dismiss(completed);
  });
  const seen = [];
  const off = source.subscribe({}, () => seen.push(source.get()));
  running.write(0);
  f.at(1100);
  running.write(110);
  assert.equal(seen.at(-1).bytesPerSecond, 100);
  f.tick(3100);
  assert.equal(seen.length, 4);
  assert.equal(report.mock.callCount(), 4);
  assert.ok(report.mock.calls.every(call => call.arguments.includes(error)));
  for (const state of seen.slice(-2)) {
    assert.equal(state.bytesPerSecond, 0);
    assert.equal(state.transfers.length, 1);
    assert.equal(state.transfers[0].name, "b");
  }
  assert.equal(f.timers.size, 0);
  leave();
  dismiss();
  off();
});

for (const readers of [1, 8]) {
  test(`the controller reads once per update and clock tick with ${readers} ${readers === 1 ? "reader" : "readers"}`, async t => {
    const f = fixture(t);
    f.start("copy");
    await f.show(Object.fromEntries(Array.from({ length: readers }, (_, i) => [i, undefined])));
    const reads = f.snapshots();
    const samples = f.observations();
    for (let i = 0; i < 16; i++) {
      await act(() => { f.at(i * 100); f.calls[0].write(i * 10); });
    }
    assert.equal(f.timers.size, 1);
    for (let i = 16; i <= 35; i++) await act(() => f.tick(i * 100));
    assert.equal(f.timers.size, 0);
    assert.equal(f.snapshots() - reads, 36);
    assert.equal(f.observations() - samples, 16);
    assert.equal(f.subscriptions(), 1);
    t.diagnostic(`With ${readers} mounted, 16 producer reports, 20 clock ticks, ${f.snapshots() - reads} reads, ${f.observations() - samples} meter observations`);
  });
}
