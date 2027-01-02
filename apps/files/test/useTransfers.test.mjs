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
import { TransferRequests } from "../src/transferRequests.ts";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-transfer-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "views.mjs");
await build({
  stdin: {
    contents: `export { useTransfers, transferReadings } from "./src/useTransfers.ts";
      export { useIsTransferWindowDue } from "./src/useIsTransferWindowDue.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows } from "./src/windowState.ts";`,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const { useTransfers, transferReadings, useIsTransferWindowDue, LiveDb, FilesWindows } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

function fixture(t, store, host) {
  let now = 0;
  const calls = [];
  const queue = new TransferQueue((request, options) => {
    const work = Promise.withResolvers();
    calls.push({
      request,
      signal: options.signal,
      write(completedBytes, totalBytes = 1000, phase = "copying") {
        options.onProgress({ phase, completedBytes, totalBytes });
      },
      finish: work.resolve,
    });
    return work.promise;
  }, () => now, host, store);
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

async function database(t, path = ":memory:") {
  const db = await LiveDb.open(path);
  new FilesWindows(db);
  t.after(() => db.raw.close());
  return db;
}

test("the first reading in two windows follows the saved attempt through rollback and Keep Both", async t => {
  const db = await database(t);
  const store = new TransferRequests(db);
  const f = fixture(t, store);
  const source = transferReadings(f.queue);
  const seen = [];
  t.after(source.subscribe({}, () => seen.push(source.get())));
  await f.show({ summary: undefined, group: undefined });
  assert.throws(() => db.transaction(() => {
    f.start("ignored");
    assert.equal(source.get().transfers.length, 0);
    throw new Error("rollback");
  }), /rollback/);
  assert.equal(seen.length, 0);
  assert.equal(f.calls.length, 0);
  let id;
  await act(() => { id = f.start("original"); });
  await f.show({ summary: undefined, single: { only: id }, together: { except: new Set([id]) } });
  const { summary, single, together } = f.views;
  assert.equal(summary.transfers[0], single.transfers[0]);
  assert.deepEqual(together.transfers, []);
  await act(async () => f.calls[0].finish({ kind: "exists", sizes: { incoming: 10, existing: 3 } }));
  const answer = f.views.summary.transfers[0];
  assert.equal(answer.result, f.views.single.transfers[0].result);
  await act(() => f.queue.propose(answer.conflict, "\0fe"));
  const choice = f.views.single.transfers[0].conflict;
  const before = source.get();
  assert.throws(() => db.transaction(() => {
    f.queue.keepBoth(choice);
    throw new Error("rollback");
  }), /rollback/);
  assert.equal(source.get(), before);
  await act(() => f.queue.keepBoth(choice));
  assert.equal(f.views.single.transfers[0].targetName, "\0fe");
  assert.equal(f.views.summary.transfers[0].attempt, 2);
  f.queue.keepBoth(choice);
  f.queue.cancel(answer);
  assert.equal(f.calls.length, 2);
  assert.equal(f.calls[1].signal.aborted, false);
  for (const reading of seen) {
    assert.equal(reading.transfers.length, 1);
    assert.equal(reading.transfers[0].id, id);
    assert.equal(reading.evidence, undefined);
  }
  await act(async () => f.calls[1].finish({ kind: "copied", completedBytes: 10, isShared: false }));
  const done = f.views.single.transfers[0];
  assert.equal(done.phase, "completed");
  assert.equal(done, f.views.summary.transfers[0]);
  assert.deepEqual(done.result, store.read()[0].result);
  await act(() => f.queue.dismiss(done));
  assert.deepEqual(f.views.summary.transfers, []);
  assert.deepEqual(f.views.single.transfers, []);
});

test("a new subscriber can distinguish Skip from Stop without changing the other rate", async t => {
  const store = new TransferRequests(await database(t));
  const f = fixture(t, store);
  const a = f.start("a");
  const b = f.start("b");
  const { queue, views, calls: [left, right] } = f;
  await f.show({ all: undefined, one: { only: a }, other: { only: b } });
  await act(() => { right.write(0); f.at(1100); right.write(110); });
  await act(async () => left.finish({ kind: "exists" }));
  const original = views.one.transfers[0];
  await act(() => queue.propose(original.conflict, "different"));
  const choice = views.all.transfers[0];
  assert.equal(choice.result, original.result);
  const before = store.read();
  await act(() => queue.skip(original.conflict));
  assert.equal(store.read(), before);
  assert.equal(views.one.transfers[0].conflict, choice.conflict);
  assert.equal(views.other.bytesPerSecond, 100);
  await act(() => queue.skip(choice.conflict));
  const skipped = views.one.transfers[0];
  assert.equal(skipped.phase, "canceled");
  assert.deepEqual(skipped.result, { kind: "canceled", isSkipped: true });
  assert.deepEqual(store.read()[0].result, skipped.result);
  assert.equal(views.all.bytesPerSecond, 100);
  assert.equal(right.signal.aborted, false);
  await f.show({});
  await f.show({ late: undefined });
  assert.equal(views.late.transfers[0].result, skipped.result);
  assert.equal(views.late.bytesPerSecond, 100);
  await act(() => queue.cancel(views.late.transfers[1]));
  await act(async () => right.finish({ kind: "canceled" }));
  await f.show({ later: undefined });
  assert.deepEqual(views.later.transfers.map(row => row.result), [skipped.result, { kind: "canceled" }]);
  assert.equal(f.calls.length, 2);
});

for (const staysBusy of [false, true]) {
  const outcome = staysBusy ? "stops after a second refusal" : "starts both waiters in order";
  test("a busy copy claim " + outcome, async t => {
    const path = join(dir, t.name + ".db");
    const db = await database(t, path);
    const writer = await LiveDb.open(path);
    t.after(() => writer.raw.close());
    const store = new TransferRequests(db);
    const f = fixture(t, store);
    const names = ["first", "second", "third", "fourth"];
    const ids = names.map(name => f.start(name));
    await f.show({ summary: undefined, single: { only: ids[2] } });
    const starts = () => f.calls.map(call => call.request.name);
    assert.deepEqual(starts(), names.slice(0, 2));

    const claims = t.mock.method(store, "claim");
    t.mock.timers.enable({ apis: ["setTimeout"] });
    db.raw.exec("PRAGMA busy_timeout = 0");
    writer.raw.exec("BEGIN IMMEDIATE");
    const copied = { kind: "copied", completedBytes: 5, isShared: false };
    await act(async () => f.calls[0].finish(copied));
    await act(async () => f.calls[1].finish(copied));
    if (!staysBusy) writer.raw.exec("ROLLBACK");
    await act(() => { t.mock.timers.tick(99); });
    assert.equal(f.views.single.transfers[0]?.isQueued, true, "waiting copy no longer live");
    assert.equal(f.views.single.transfers[0], f.views.summary.transfers[0]);
    assert.equal(claims.mock.callCount(), 1);
    assert.equal(f.calls.length, 2);

    await act(() => { t.mock.timers.tick(1); });
    if (staysBusy) writer.raw.exec("ROLLBACK");
    assert.deepEqual(claims.mock.calls.map(call => call.arguments[0].name), ["third", "third", "fourth"]);
    if (staysBusy) {
      assert.equal(f.views.single.evidence[0].status, "unstarted");
      assert.equal(f.views.single.evidence[0], f.views.summary.evidence[2]);
    } else {
      assert.deepEqual(starts(), names);
      assert.equal(writer.get("SELECT state FROM transfer_requests WHERE id = ?", [ids[2]]).state, "claimed");
      assert.equal(f.views.single.transfers[0].isQueued, false);
      await act(async () => f.calls[2].finish(copied));
      await act(async () => f.calls[3].finish(copied));
      assert.equal(f.views.single.transfers[0].result, f.views.summary.transfers[2].result);
    }
    await act(() => { t.mock.timers.tick(1000); });
    assert.equal(claims.mock.callCount(), 3);
    assert.deepEqual(starts(), staysBusy ? names.slice(0, 2) : names);
    const reopened = new TransferRequests(await database(t, path));
    const run = t.mock.fn();
    const queue = new TransferQueue(run, undefined, undefined, reopened);
    const history = transferReadings(queue).get();
    assert.deepEqual(history.transfers, []);
    assert.deepEqual(history.evidence.map(row => row.result?.kind ?? row.status),
      staysBusy ? ["uncertain", "uncertain", "unstarted", "unstarted"] : names.map(() => "copied"));
    assert.equal(run.mock.callCount(), 0);
  });
}

test("a busy conflict save restores both readers during Finish without repeating the copy", async t => {
  const path = join(dir, "busy.db");
  const db = await database(t, path);
  const writer = await LiveDb.open(path);
  t.after(() => writer.raw.close());
  const store = new TransferRequests(db);
  let onQuit, quits = 0;
  const f = fixture(t, store, {
    setUnfinishedWork(work) { onQuit = work?.onQuitRequest; return true; },
    quit() { quits++; },
  });
  const id = f.start("note");
  f.start("other");
  await f.show({ summary: undefined, single: { only: id } });
  await act(() => onQuit());
  await act(() => f.queue.answerQuit(f.views.single.quit, "finish"));
  t.mock.timers.enable({ apis: ["setTimeout"] });
  db.raw.exec("PRAGMA busy_timeout = 0");
  writer.raw.exec("BEGIN IMMEDIATE");
  const conflict = { kind: "exists", sizes: { incoming: 5, existing: 3 } };
  await act(async () => f.calls[0].finish(conflict));
  assert.equal(f.views.single.evidence[0].status, "uncertain");
  assert.equal(f.views.single.evidence[0], f.views.summary.evidence[0]);
  assert.deepEqual(f.views.single.transfers, []);
  writer.raw.exec("ROLLBACK");
  const copied = { kind: "copied", completedBytes: 5, isShared: false };
  await act(async () => f.calls[1].finish(copied));
  assert.equal(f.views.summary.transfers[0].result.kind, "copied");
  assert.equal(quits, 0);
  await act(() => { t.mock.timers.tick(1000); });
  const row = f.views.single.transfers[0];
  assert.equal(row?.phase, "conflict");
  assert.deepEqual(row.result, conflict);
  assert.equal(row.result, f.views.summary.transfers[0].result);
  assert.equal(row.conflict, f.views.summary.transfers[0].conflict);
  assert.equal(f.views.summary.quit.phase, "finish");
  assert.equal(f.calls.length, 2);
  await act(() => f.queue.propose(row.conflict, "note 2"));
  const choice = f.views.summary.transfers[0].conflict;
  await act(() => f.queue.keepBoth(choice));
  f.queue.keepBoth(choice);
  assert.equal(f.calls.length, 3);
  assert.equal(f.views.single.transfers[0].targetName, "note 2");
  await act(async () => f.calls[2].finish(copied));
  assert.equal(quits, 1);
  assert.equal(f.views.summary.quit.phase, "ended");
  const reopened = new TransferRequests(await database(t, path));
  assert.deepEqual(reopened.read().map(row => row.result), [copied, copied]);
  assert.equal(reopened.read()[0].request.attempt, 2);
});

for (const outcome of [{ kind: "copied", completedBytes: 12, isShared: false }, { kind: "failed", code: "EIO" }]) {
  const copy = outcome.kind === "copied" ? "a successful copy" : "a failed copy";
  for (const first of [0, 1]) {
    test("a busy pair saves " + copy + (first ? " before" : " after") + " a conflict", async t => {
      const path = join(dir, t.name + ".db");
      const db = await database(t, path);
      const writer = await LiveDb.open(path);
      t.after(() => writer.raw.close());
      const store = new TransferRequests(db);
      const writes = t.mock.method(store, "answer");
      const f = fixture(t, store);
      f.start("note");
      f.start("other");
      f.calls[1].write(3, 12);
      await f.show({ left: undefined, right: undefined });
      t.mock.timers.enable({ apis: ["setTimeout"] });
      db.raw.exec("PRAGMA busy_timeout = 0");
      writer.raw.exec("BEGIN IMMEDIATE");
      const results = [{ kind: "exists", sizes: { incoming: 5, existing: 3 } }, outcome];
      for (const index of [first, 1 - first]) {
        await act(async () => f.calls[index].finish(results[index]));
      }
      writer.raw.exec("ROLLBACK");
      for (const view of Object.values(f.views)) {
        assert.deepEqual(view.evidence.map(row => row.status), ["uncertain", "uncertain"]);
        assert.equal(view.evidence[1].progress.completedBytes, 3);
      }
      await act(() => { t.mock.timers.tick(1000); });
      for (const view of Object.values(f.views)) {
        assert.deepEqual(view.transfers.map(row => row.result), results);
        assert.equal(view.evidence, undefined);
      }
      assert.equal(f.views.left.transfers[0].conflict, f.views.right.transfers[0].conflict);
      assert.deepEqual(writes.mock.calls.map(call => call.result), ["busy", "busy", "matched", "matched"]);
      const reopened = new TransferRequests(await database(t, path)).read();
      assert.deepEqual(reopened.map(row => row.result), results);
      assert.ok(reopened.every(row => !row.isCurrentSession));
      assert.equal(f.calls.length, 2);
    });
  }
}

test("a retry answered at admission never disappears from the live reading", async t => {
  const f = fixture(t, new TransferRequests(await database(t)));
  const source = transferReadings(f.queue);
  const seen = [];
  t.after(source.subscribe({}, () => seen.push(source.get())));
  const id = f.queue.enqueue({ operation: "copy", source: "From", destination: "To", name: "a" });
  const first = source.get().transfers[0];
  assert.equal(first.result.kind, "unsupported");
  f.queue.retry(first);
  const retry = source.get().transfers[0];
  assert.equal(retry.attempt, 2);
  f.queue.dismiss(first);
  assert.equal(source.get().transfers[0], retry);
  assert.equal(f.calls.length, 0);
  for (const reading of seen) {
    assert.deepEqual(reading.transfers.map(row => row.id), [id]);
    assert.equal(reading.evidence, undefined);
  }
});

test("both readers keep the same Quit question and a late committed result after Stop", async t => {
  const store = new TransferRequests(await database(t));
  let onQuit, quits = 0;
  const f = fixture(t, store, {
    setUnfinishedWork(work) { onQuit = work?.onQuitRequest; return true; },
    quit() { quits++; },
  });
  const id = f.start("rename", "move");
  await f.show({ summary: undefined, single: { only: id } });
  await act(() => onQuit());
  assert.equal(f.views.summary.quit, f.views.single.quit);
  await act(() => f.queue.answerQuit(f.views.single.quit, "stop"));
  assert.equal(f.calls[0].signal.aborted, true);
  assert.equal(f.views.summary.transfers[0].isCanceling, true);
  assert.equal(quits, 0);
  await act(async () => f.calls[0].finish({ kind: "moved", destinationStatus: "unverified" }));
  assert.equal(quits, 1);
  const done = f.views.summary.transfers[0];
  assert.equal(done, f.views.single.transfers[0]);
  assert.equal(done.result.destinationStatus, "unverified");
  assert.deepEqual(done.result, store.read()[0].result);
});

test("a missed sample and a refused result cannot turn into a visible completion", async t => {
  const db = await database(t);
  const store = new TransferRequests(db);
  const f = fixture(t, store);
  const id = f.start("copy");
  const source = transferReadings(f.queue);
  const states = [];
  t.after(source.subscribe({}, () => states.push(source.get())));
  await f.show({ a: undefined, b: { only: id } });
  const call = f.calls[0];
  await act(() => { call.write(0); f.at(1100); call.write(110); });
  const live = f.views.a.transfers[0];
  assert.equal(live.bytesPerSecond, 100);
  assert.equal(live, f.views.b.transfers[0]);
  const last = source.get();
  db.raw.exec(`CREATE TEMP TRIGGER skip BEFORE UPDATE ON transfer_requests
    BEGIN SELECT RAISE(IGNORE); END`);
  await act(() => { f.at(1200); call.write(120); });
  assert.equal(source.get(), last);
  db.raw.exec("DROP TRIGGER skip");
  db.raw.exec(`CREATE TEMP TRIGGER refuse BEFORE UPDATE ON transfer_requests
    BEGIN SELECT RAISE(ABORT, 'full'); END`);
  await act(() => { f.at(1400); call.write(1000, 1000, "finalizing"); });
  assert.equal(source.get(), last);
  assert.equal(f.observations(), 2);
  assert.equal(f.views.a.transfers[0].completedBytes, 110);
  assert.equal(f.views.b.transfers[0].phase, "copying");
  await act(async () => call.finish({ kind: "copied", completedBytes: 1000, isShared: false }));
  assert.equal(f.queue.snapshot().transfers[0].phase, "completed");
  assert.ok(states.every(state => state.transfers.every(row => row.phase !== "completed")));
  assert.deepEqual(f.views.a.transfers, []);
  const [record] = f.views.a.evidence;
  assert.equal(record, f.views.b.evidence[0]);
  assert.equal(record.status, "uncertain");
  assert.equal(record.progress.completedBytes, 110);
  assert.equal(record.result, undefined);
  assert.equal(f.views.a.bytesPerSecond, undefined);
  assert.equal(f.timers.size, 0);
  db.raw.exec("DROP TRIGGER refuse");
  f.queue.retry(live);
  f.queue.dismiss(live);
  assert.equal(f.calls.length, 1);
  assert.equal(store.read()[0].state, "claimed");
});

test("reopening reads each saved state and both exact locations without a rate, action or dispatch", async t => {
  const path = join(dir, "earlier.db");
  const db = await LiveDb.open(path);
  new FilesWindows(db);
  const writer = new TransferRequests(db);
  const attempts = ["pending", "claimed", "answered"].map((id, i) => ({
    id, operation: i === 0 ? "move" : "copy", source: "From/\0ff", name: "\0fe",
    destination: "Other/\0fc", targetName: i ? "\0fd" : "\0fe", attempt: i + 1,
  }));
  writer.submit(attempts.map(request => ({ request })), () => {});
  for (const request of attempts.slice(1)) assert.equal(writer.claim(request), true);
  writer.progress(attempts[1], { phase: "copying", completedBytes: 10, totalBytes: 10 });
  writer.answer(attempts[2], { kind: "exists", sizes: { incoming: 10, existing: 3 } }, "claimed");
  db.raw.close();

  const reopened = await database(t, path);
  const store = new TransferRequests(reopened);
  const f = fixture(t, store);
  await f.show({ all: undefined, separate: { only: "claimed" }, group: { except: new Set(["claimed"]) } });
  const { all, separate, group } = f.views;
  assert.deepEqual(all.transfers, []);
  assert.deepEqual(all.evidence.map(row => row.request), attempts);
  assert.deepEqual(all.evidence.map(row => row.status), ["unstarted", "uncertain", "answered"]);
  assert.equal(separate.evidence[0], all.evidence[1]);
  assert.deepEqual(group.evidence, [all.evidence[0], all.evidence[2]]);
  assert.equal(all.evidence[1].progress.completedBytes, 10);
  assert.equal(all.isMeasuring, false);
  assert.equal(all.bytesPerSecond, undefined);
  assert.equal(all.evidence[2].result.kind, "exists");
  assert.ok(Object.isFrozen(all.evidence[2].result.sizes));
  assert.ok(all.evidence.every(row => Object.isFrozen(row) && Object.isFrozen(row.request) && !("conflict" in row)));
  assert.equal(f.timers.size, 0);
  assert.equal(f.calls.length, 0);
  assert.equal(f.queue.windowReason(new Set()), undefined);
  assert.equal(store.read().length, 3);
});

test("saved Skip survives reopening beside a legacy cancellation and an unanswered claim", async t => {
  const path = join(dir, "skipped.db");
  const db = await LiveDb.open(path);
  new FilesWindows(db);
  const store = new TransferRequests(db);
  const request = { operation: "copy", source: "From", name: "note", destination: "To" };
  const previous = { ...request, targetName: "note", attempt: 1 };
  const unknown = { ...previous, id: "unknown" };
  store.submit([
    { request: { ...previous, id: "old" }, result: { kind: "canceled" } },
    { request: unknown },
  ], () => {});
  assert.ok(store.claim(unknown));
  const queue = new TransferQueue(async () => ({ kind: "exists" }), undefined, undefined, store);
  const id = queue.enqueue(request, {
    sourceParent: Uint8Array.of(1), item: Uint8Array.of(2), destinationParent: Uint8Array.of(3),
  });
  await new Promise(resolve => setImmediate(resolve));
  queue.skip(queue.snapshot().transfers[0].conflict);
  db.raw.close();

  const f = fixture(t, new TransferRequests(await database(t, path)));
  await f.show({ all: undefined, one: { only: id } });
  const { all, one } = f.views;
  assert.deepEqual(all.transfers, []);
  assert.deepEqual(all.evidence.map(row => row.status), ["answered", "uncertain", "answered"]);
  assert.deepEqual(all.evidence.map(row => row.result), [
    { kind: "canceled" }, undefined, { kind: "canceled", isSkipped: true },
  ]);
  assert.equal(one.evidence[0], all.evidence[2]);
  assert.equal(f.calls.length, 0);
  assert.equal(f.timers.size, 0);
});

test("a second session may still be working and can publish an answer without our queue", async t => {
  const db = await database(t);
  const writer = new TransferRequests(db);
  const f = fixture(t, new TransferRequests(db));
  const request = { operation: "move", source: "From", destination: "To", name: "a", targetName: "a", id: "other", attempt: 1 };
  await f.show({ summary: undefined, single: { only: request.id } });
  const record = () => {
    const { summary, single } = f.views;
    assert.deepEqual(summary.transfers, []);
    assert.equal(summary.evidence[0], single.evidence[0]);
    assert.equal(summary.evidence.length, 1);
    return summary.evidence[0];
  };
  await act(() => writer.submit([{ request }], () => {}));
  assert.equal(record().status, "unstarted");
  await act(() => { assert.ok(writer.claim(request)); });
  const uncertain = record();
  assert.equal(uncertain.status, "uncertain");
  const result = { kind: "moved", destinationStatus: "changed" };
  assert.throws(() => db.transaction(() => {
    writer.answer(request, result, "claimed");
    throw new Error("rollback");
  }), /rollback/);
  assert.equal(record(), uncertain);
  await act(() => writer.answer(request, result, "claimed"));
  assert.equal(record().status, "answered");
  assert.deepEqual(record().result, result);
  assert.equal(f.calls.length, 0);
  assert.equal(f.timers.size, 0);
});

test("eight readers reuse the saved history while each committed sample reaches the meter once", async t => {
  const db = await database(t);
  const writer = new TransferRequests(db);
  writer.submit(Array.from({ length: 128 }, (_, i) => ({
    request: { operation: "copy", source: "Old", destination: "To", name: "x", targetName: "x", id: String(i), attempt: 1 },
    result: { kind: "copied", completedBytes: i, isShared: false },
  })), () => {});
  const store = new TransferRequests(db);
  const f = fixture(t, store);
  f.start("live");
  await f.show(Object.fromEntries(Array.from({ length: 8 }, (_, i) => [i, undefined])));
  const evidence = f.views[0].evidence;
  assert.equal(evidence.length, 128);
  const request = store.read().at(-1).request;
  const reads = f.snapshots();
  const parse = JSON.parse;
  const decoded = [];
  t.mock.method(JSON, "parse", (text, revive) => {
    const value = parse(text, revive);
    if (value?.source || value?.kind || value?.phase) decoded.push(value);
    return value;
  });
  for (let i = 0; i < 16; i++) {
    await act(() => { f.at(i * 100); f.calls[0].write(i * 10); });
    const { transfers } = f.views[0];
    assert.equal(transfers.length, 1);
    assert.equal(transfers[0].completedBytes, i * 10);
    for (const view of Object.values(f.views)) {
      assert.equal(view.evidence, evidence);
      assert.equal(view.transfers[0], transfers[0]);
    }
  }
  assert.equal(f.views[0].bytesPerSecond, 100);
  assert.equal(f.subscriptions(), 1);
  assert.equal(f.observations(), 16);
  assert.equal(f.snapshots() - reads, 16);
  assert.equal(store.read().at(-1).request, request);
  assert.equal(decoded.length, 16);
  assert.ok(decoded.every(row => row.phase === "copying"));
});

test("a cut-off folder copy has a folder to show only where one was recorded as made", async t => {
  const db = await database(t);
  const writer = new TransferRequests(db);
  const f = fixture(t, new TransferRequests(db));
  const items = { copied: 2, total: 5 };
  const saved = {
    // Cut off during the count, or before anything was saved: nothing was made.
    silent: undefined,
    counting: { phase: "discovering", completedBytes: 0, items: { copied: 0, total: 3 } },
    // Saved before the identity was.
    old: { phase: "copying", completedBytes: 10, items },
    made: { phase: "copying", completedBytes: 10, items, item: "abcd" },
  };
  await f.show({ all: undefined });
  for (const [id, progress] of Object.entries(saved)) {
    const request = { operation: "copy", source: "From", destination: "To", name: id, targetName: id, id, attempt: 1, isFolder: true };
    await act(() => writer.submit([{ request }], () => {}));
    await act(() => {
      assert.ok(writer.claim(request));
      if (progress) assert.ok(writer.progress(request, progress));
    });
  }
  const [silent, counting, old, made] = f.views.all.evidence.map(record => record.result);
  assert.deepEqual([silent, counting], [{ kind: "canceled" }, { kind: "canceled" }]);
  assert.deepEqual([old.folder.copied, old.folder.total, old.folder.item], [2, 5, undefined]);
  assert.equal(made.folder.item, "abcd");
});

// The window for a quick paste comes after half a second (pasteDelay.ts).
function due(t) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  let isDue;
  let tree;
  t.after(() => act(() => tree?.unmount()));
  function View({ rows, hasBrowser, isAsking, delay }) {
    isDue = useIsTransferWindowDue(rows, hasBrowser, isAsking, delay);
    return null;
  }
  return {
    async show(rows, { hasBrowser = true, isAsking = false, delay = 500 } = {}) {
      const element = h(View, { rows, hasBrowser, isAsking, delay });
      await act(() => {
        if (tree) tree.update(element);
        else tree = create(element);
      });
      return isDue;
    },
    async pass(ms) {
      await act(() => t.mock.timers.tick(ms));
      return isDue;
    },
  };
}

const copying = { phase: "copying", result: undefined };
const finished = { phase: "completed", result: { kind: "copied", completedBytes: 1, isShared: false } };

test("the window of a paste comes once it has lasted, and a quicker one shows none", async t => {
  const window = due(t);
  assert.equal(await window.show([copying]), false);
  assert.equal(await window.pass(499), false);
  assert.equal(await window.pass(1), true);
  // Once shown it stays, also when the work ends, until there is no row.
  assert.equal(await window.show([finished]), true);
  assert.equal(await window.show([]), false);
  assert.equal(await window.show([copying]), false);
  assert.equal(await window.pass(100), false);
  assert.equal(await window.show([finished]), false);
  assert.equal(await window.pass(1000), false);
  assert.equal(await window.show([finished], { delay: 0 }), true);
});

for (const [said, row] of [
  ["a failure", { phase: "failed", result: { kind: "failed" } }],
  ["a full disk", { phase: "failed", result: { kind: "noSpace", side: "to" } }],
  ["a taken name", { phase: "conflict", result: { kind: "exists" } }],
  ["a folder to check", { phase: "completed", result: { kind: "copied", isFolderUnverified: true } }],
  ["details that were not kept", { phase: "completed", result: { kind: "copied", notKept: ["attributes"] } }],
]) {
  test(`${said} inside the half second is shown at once`, async t => {
    const window = due(t);
    assert.equal(await window.show([copying]), false);
    await window.pass(100);
    assert.equal(await window.show([row]), true);
    assert.equal(await window.pass(1000), true);
  });
}

for (const [moment, options] of [["Quit", { isAsking: true }], ["the last window closing", { hasBrowser: false }]]) {
  test(`${moment} inside the half second brings the window at once`, async t => {
    const window = due(t);
    assert.equal(await window.show([copying]), false);
    await window.pass(100);
    assert.equal(await window.show([copying], options), true);
    // A failure that follows has its window already.
    assert.equal(await window.show([{ phase: "failed", result: { kind: "failed" } }], options), true);
    assert.equal(await window.show([], { hasBrowser: false }), false);
  });
}
