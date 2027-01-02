import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, readdir, rm, stat, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { addonPath } from "@rouge-kit/react/addon";
import { build } from "esbuild";
import { TransferQueue } from "../src/transferQueue.ts";
import { TransferRequests } from "../src/transferRequests.ts";

// The same SQLite and migrations as the app. LiveDb uses TS parameter properties.
const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "transfer-requests-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "state.mjs");
await build({
  stdin: {
    contents: `export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows } from "./src/windowState.ts";`,
    resolveDir: app,
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "bun:*", "@rouge-kit/react/platform"],
});
const url = pathToFileURL(bundle).href;
const { LiveDb, FilesWindows } = await import(url);
const binding = { sourceParent: Uint8Array.of(1), destinationParent: Uint8Array.of(2), item: Uint8Array.of(3) };
const request = { operation: "copy", source: "From", name: "note", destination: "To" };
const turn = () => new Promise(resolve => setImmediate(resolve));

async function session(t, quit = assert.fail) {
  const path = join(dir, t.name + ".db");
  const db = await LiveDb.open(path);
  const windows = new FilesWindows(db);
  const observer = await LiveDb.open(path);
  t.after(() => { observer.raw.close(); db.raw.close(); });
  const store = new TransferRequests(db);
  const work = [];
  const calls = [];
  const queue = new TransferQueue((request, options) => {
    const saved = observer.get("SELECT request, state FROM transfer_requests WHERE id = ?", [request.id]);
    const { promise, resolve } = Promise.withResolvers();
    calls.push({ request, options, saved, finish: resolve });
    return promise;
  }, undefined, { setUnfinishedWork(value) { work.push(value); return true; }, quit }, store);
  return { db, windows, store, queue, work, calls, observer };
}

test("an upgrade from v4 preserves the window and creates no work", async t => {
  const { db, windows, store } = await session(t);
  const key = windows.create();
  const before = windows.get(key);
  db.raw.exec(`ALTER TABLE open_windows DROP COLUMN run_id;
    ALTER TABLE open_windows DROP COLUMN is_closed;
    DROP TABLE last_active_window;
    ALTER TABLE open_windows DROP COLUMN folder_view;
    DROP TABLE last_closed_window;
    ALTER TABLE open_windows DROP COLUMN placement_id;
    DROP TABLE transfer_requests;
    PRAGMA user_version = 4`);
  const after = new FilesWindows(db);
  assert.deepEqual(after.get(key), before);
  assert.equal(db.get("PRAGMA user_version").user_version, 8);
  assert.deepEqual(store.read(), []);
});

test("a v5 upgrade preserves an open window ID and pending transfer through rollback and retry", async t => {
  const { db, windows, store } = await session(t);
  const key = windows.create("Work");
  db.raw.exec(`ALTER TABLE open_windows DROP COLUMN run_id;
    ALTER TABLE open_windows DROP COLUMN is_closed;
    DROP TABLE last_active_window;
    ALTER TABLE open_windows DROP COLUMN folder_view;
    DROP TABLE last_closed_window;
    ALTER TABLE open_windows DROP COLUMN placement_id;
    INSERT INTO transfer_requests (id, session, batch, request, state)
      VALUES ('one', 'earlier', 'original', '{"name":"note"}', 'pending');
    PRAGMA user_version = 5`);
  const before = store.read();
  assert.throws(() => db.transaction(() => {
    new FilesWindows(db);
    throw new Error("interrupted");
  }), /interrupted/);
  assert.equal(db.get("PRAGMA user_version").user_version, 5);
  const after = new FilesWindows(db);
  assert.equal(after.placement(key), key);
  assert.equal(after.get(key).path, "Work");
  assert.deepEqual(store.read(), before);
  after.retire(key);
  assert.equal(after.nextPlacement(), key);
});

test("v6 retry preserves visits, independent placements and pending work without assuming focus", async t => {
  const { db, windows, store } = await session(t);
  const closed = windows.open();
  closed.finish("closed");
  const saved = windows.open(windows.create("Work"));
  saved.update({ selected: ["note"], direction: "descending" });
  saved.sidebar.resize(275);
  saved.sidebar.setCollapsed(true);
  saved.finish("ended");
  const place = windows.create();
  windows.retire(place);
  db.raw.exec(`ALTER TABLE open_windows DROP COLUMN run_id;
    ALTER TABLE open_windows DROP COLUMN is_closed;
    DROP TABLE last_active_window;
    ALTER TABLE open_windows DROP COLUMN folder_view;
    INSERT INTO transfer_requests (id, session, batch, request, state)
      VALUES ('one', 'earlier', 'original', '{"name":"note"}', 'pending');
    PRAGMA user_version = 6`);
  const before = store.read();
  assert.throws(() => db.transaction(() => {
    new FilesWindows(db);
    throw new Error("interrupted");
  }), /interrupted/);
  assert.equal(db.get("PRAGMA user_version").user_version, 6);
  const after = new FilesWindows(db);
  assert.equal(db.get("PRAGMA user_version").user_version, 8);
  assert.deepEqual(after.get(saved.key), { path: "Work", selected: ["note"], direction: "descending" });
  assert.equal(after.placement(saved.key), closed.id);
  assert.equal(after.nextPlacement(), place);
  const restored = after.open(saved.key);
  assert.equal(restored.view.get(), "list");
  assert.deepEqual(restored.sidebar.get(), { width: 275, isCollapsed: true });
  const fresh = after.open();
  assert.deepEqual(fresh.sidebar.get(), { width: 200, isCollapsed: false });
  assert.deepEqual(store.read(), before);
  restored.finish("ended");
  fresh.finish("closed");
});

test("a v7 retry keeps existing windows without an inferred owner and leaves transfers alone", async t => {
  const { db, windows, store } = await session(t);
  const id = windows.create();
  windows.retire(id);
  const work = windows.open(windows.create("Work"));
  work.view.set("columns");
  work.sidebar.resize(250);
  work.activate();
  const other = windows.create();
  work.finish("ended");
  db.raw.exec(`ALTER TABLE open_windows DROP COLUMN run_id;
    ALTER TABLE open_windows DROP COLUMN is_closed;
    INSERT INTO transfer_requests (id, session, batch, request, state)
      VALUES ('one', 'earlier', 'original', '{"name":"note"}', 'pending');
    PRAGMA user_version = 7`);
  const before = db.raw.all("SELECT * FROM open_windows ORDER BY rowid");
  const transfers = store.read();
  assert.throws(() => db.transaction(() => {
    new FilesWindows(db, "current");
    throw new Error("interrupted");
  }), /interrupted/);
  assert.equal(db.get("PRAGMA user_version").user_version, 7);
  assert.deepEqual(db.raw.all("SELECT * FROM open_windows ORDER BY rowid"), before);
  const after = new FilesWindows(db, "current");
  assert.equal(db.get("PRAGMA user_version").user_version, 8);
  assert.deepEqual(after.restoreKeys([id, other]), [
    { id, key: work.key, run: null }, { id: other, key: other, run: null },
  ]);
  assert.deepEqual(db.raw.all("SELECT * FROM open_windows ORDER BY rowid").map(row => ({ ...row })),
    before.map(row => ({ ...row, run_id: null, is_closed: 0 })));
  assert.deepEqual(store.read(), transfers);
});

test("a refused group and an outer rollback leave no work or Quit guard, even with a later identical selection", async t => {
  const { db, store, queue, work, calls } = await session(t);
  const group = [request, { ...request, name: "next" }].map(request => ({ request, binding }));
  db.raw.exec(`CREATE TRIGGER refuse BEFORE INSERT ON transfer_requests WHEN
    (SELECT count(*) FROM transfer_requests) = 1 BEGIN SELECT RAISE(ABORT, 'full'); END`);
  assert.throws(() => queue.enqueueAll(group), /full/);
  db.raw.exec("DROP TRIGGER refuse");
  assert.throws(() => db.transaction(() => {
    queue.enqueueAll(group);
    assert.equal(db.get("SELECT count(*) AS n FROM transfer_requests").n, 2);
    assert.deepEqual(calls, []);
    throw new Error("rollback");
  }), /rollback/);
  await turn();
  assert.deepEqual(store.read(), []);
  assert.deepEqual(queue.snapshot().transfers, []);
  assert.deepEqual(work, []);
  assert.deepEqual(calls, []);
  db.transaction(() => {
    queue.enqueueAll(group);
    assert.deepEqual(calls, []);
  });
  assert.equal(calls.length, 2);
  assert.equal(store.claim(calls[0].request), false);
  for (const { request, saved, finish } of calls) {
    assert.equal(saved.state, "claimed");
    assert.deepEqual(JSON.parse(saved.request), request);
    finish({ kind: "canceled" });
  }
  await turn();
  assert.equal(work.at(-1), undefined);
});

for (const cause of ["absent", "refused", "uncertain", "rolled back"]) {
  test("no producer when the claim is " + cause, async t => {
    const { db, store, queue, work, calls } = await session(t);
    if (cause === "rolled back") {
      const claim = store.claim.bind(store);
      let allowed;
      t.mock.method(store, "claim", request => {
        assert.throws(() => db.transaction(() => {
          allowed = claim(request);
          throw new Error("rollback");
        }), /rollback/);
        return allowed;
      });
    } else if (cause === "uncertain") {
      const claim = store.claim.bind(store);
      t.mock.method(store, "claim", request => {
        claim(request);
        throw new Error("lost acknowledgement");
      });
    } else {
      db.raw.exec(`CREATE TRIGGER refuse BEFORE UPDATE ON transfer_requests
        BEGIN SELECT RAISE(${cause === "absent" ? "IGNORE" : "ABORT, 'full'"}); END`);
    }
    queue.enqueue(request, binding);
    await turn();
    assert.equal(store.read()[0].state, cause === "uncertain" ? "claimed" : "pending");
    assert.deepEqual(calls, []);
    assert.equal(queue.snapshot().transfers.length, 0);
    assert.ok(work[0]);
    assert.equal(work.at(-1), undefined);
  });
}

test("a rolled back Keep Both leaves both offers intact until the new name commits", async t => {
  const { db, store, queue, calls } = await session(t);
  queue.enqueue(request, binding);
  queue.enqueue({ ...request, source: "Other", operation: "move" }, binding);
  for (const call of calls) call.finish({ kind: "exists" });
  await turn();
  const rows = () => queue.snapshot().transfers;
  for (const row of rows()) queue.suggest(row.conflict);
  const [a, b] = rows();
  assert.equal(b.conflict.proposal.key, "note 2");
  assert.throws(() => db.transaction(() => {
    queue.keepBoth(a.conflict);
    throw new Error("rollback");
  }), /rollback/);
  assert.equal(rows()[0].conflict, a.conflict);
  assert.equal(rows()[1].conflict, b.conflict);
  queue.keepBoth(a.conflict);
  assert.equal(rows()[1].conflict.proposal.key, "note 3");
  assert.deepEqual(store.read().find(entry => entry.request.id === b.id).request,
    { ...request, source: "Other", operation: "move", attempt: 1, targetName: "note", id: b.id });
  assert.equal(calls.length, 3);
  calls[2].finish({ kind: "copied", completedBytes: 1, isShared: false });
  await turn();
});

test("two readers see one exact conflict, fresh Keep Both, late success after Stop and dismissal", async t => {
  const { db, store, queue, calls } = await session(t);
  const follow = () => {
    const readings = [];
    t.after(store.subscribe(() => readings.push(store.read())));
    return readings;
  };
  const a = follow();
  const b = follow();
  const id = queue.enqueue({ ...request, source: "From/\0ff" }, binding);
  calls[0].finish({ kind: "exists" });
  await turn();
  const row = () => queue.snapshot().transfers[0];
  queue.propose(row().conflict, "\0fe");
  const shown = row().conflict;
  assert.throws(() => db.transaction(() => {
    queue.keepBoth(shown);
    throw new Error("rollback");
  }), /rollback/);
  assert.equal(calls.length, 1);
  queue.keepBoth(shown);
  queue.keepBoth(shown);
  assert.equal(calls.length, 2);
  const copy = calls[1];
  assert.deepEqual(JSON.parse(copy.saved.request), { ...request, id, source: "From/\0ff", targetName: "\0fe", attempt: 2 });
  const progress = { phase: "finalizing", completedBytes: 5, totalBytes: 5 };
  copy.options.onProgress(progress);
  assert.deepEqual(store.read()[0].progress, progress);
  queue.cancel(row());
  assert.ok(copy.options.signal.aborted);
  const published = { kind: "copied", isFolderUnverified: true, completedBytes: 5, isShared: false };
  copy.finish(published);
  await turn();
  calls[0].options.onProgress(progress);
  queue.retry(row());
  assert.equal(calls.length, 2);
  assert.deepEqual(store.read()[0].result, published);
  queue.dismiss(row());
  assert.deepEqual(store.read(), []);
  assert.deepEqual(a, b);
  assert.deepEqual(a.map(rows => rows[0]?.state), ["pending", "claimed", "answered", "pending", "claimed", "claimed", "answered", undefined]);
});

test("Stop during claim prevents dispatch, and a waiting cancellation survives the next free slot", async t => {
  const { store, queue, calls, work } = await session(t);
  const stop = store.subscribe(() => {
    if (store.read()[0]?.state === "claimed") queue.cancel(queue.snapshot().transfers[0]);
  });
  queue.enqueue(request, binding);
  stop();
  assert.equal(calls.length, 0);
  assert.equal(store.read()[0].result.kind, "canceled");
  queue.enqueueAll(["a", "b", "c"].map(name => ({ request: { ...request, name }, binding })));
  assert.equal(calls.length, 2);
  queue.cancel(queue.snapshot().transfers.at(-1));
  for (const call of calls) call.finish({ kind: "canceled" });
  await turn();
  assert.equal(calls.length, 2);
  assert.deepEqual(store.read().map(row => row.result.kind), Array(4).fill("canceled"));
  assert.equal(work.at(-1), undefined);
});

for (const outcome of ["matched", "changed", "busy"]) {
  test("canceling a waiting copy during its claim delay keeps the last save bounded when " + outcome, async t => {
    const quit = t.mock.fn();
    const { db, observer, queue, calls, work, store } = await session(t, quit);
    const copied = { kind: "copied", completedBytes: 12, isShared: false };
    const sample = { phase: "copying", completedBytes: 4, totalBytes: 12 };
    const ids = queue.enqueueAll(["a", "b", "c", "d"].map(name => ({ request: { ...request, name }, binding })));
    calls[0].options.onProgress(sample);
    work.at(-1).onQuitRequest();
    queue.answerQuit(queue.snapshot().quit, "finish");
    const writes = t.mock.method(store, "answer");
    db.raw.exec("PRAGMA busy_timeout = 0");
    t.mock.timers.enable({ apis: ["setTimeout"] });
    observer.raw.exec("BEGIN IMMEDIATE");
    calls[0].finish(copied);
    await turn();
    t.mock.timers.tick(50);
    const waiting = queue.snapshot().transfers[2];
    assert.equal(waiting.isQueued, true);
    queue.cancel(waiting);
    queue.cancel(waiting);
    observer.raw.exec("ROLLBACK");

    // The delayed claim must now start d. The cancellation is due 50 ms later.
    t.mock.timers.tick(50);
    assert.deepEqual(calls.map(call => call.request.name), ["a", "b", "d"]);
    calls[1].finish(copied);
    calls[2].finish(copied);
    await turn();
    t.mock.timers.tick(49);
    assert.equal(quit.mock.callCount(), 0, "Finish lost the waiting cancellation");
    if (outcome === "changed") {
      db.raw.run("UPDATE transfer_requests SET progress = ? WHERE id = ?", [JSON.stringify(sample), ids[2]]);
    }
    if (outcome === "busy") observer.raw.exec("BEGIN IMMEDIATE");
    t.mock.timers.tick(1);
    if (outcome === "busy") observer.raw.exec("ROLLBACK");
    assert.equal(quit.mock.callCount(), 1);
    t.mock.timers.tick(1000);
    const saves = writes.mock.calls.filter(call => call.arguments[0].id === ids[2]);
    assert.deepEqual(saves.map(call => call.result), ["busy", outcome]);
    const rows = observer.raw.all("SELECT state, result, progress FROM transfer_requests ORDER BY rowid");
    assert.deepEqual(rows.map(row => row.result ? JSON.parse(row.result).kind : row.state),
      ["copied", "copied", outcome === "matched" ? "canceled" : "pending", "copied"]);
    assert.equal(rows[0].progress, null);
    assert.equal(rows[2].progress, outcome === "changed" ? JSON.stringify(sample) : null);
    assert.equal(calls.length, 3);
  });
}

async function blockedAnswer(t, result = { kind: "exists" }, { isFinishing = false } = {}) {
  const quit = t.mock.fn();
  const { db, observer, store, queue, work, calls } = await session(t, quit);
  queue.enqueue(request, binding);
  if (isFinishing) {
    work.at(-1).onQuitRequest();
    queue.answerQuit(queue.snapshot().quit, "finish");
  }
  db.raw.exec("PRAGMA busy_timeout = 0");
  observer.raw.exec("BEGIN IMMEDIATE");
  const pending = new Set();
  t.mock.method(globalThis, "setTimeout", fn => { pending.add(fn); return fn; });
  t.mock.method(globalThis, "clearTimeout", fn => pending.delete(fn));
  const writes = t.mock.method(store, "answer");
  calls[0].finish(result);
  await turn();
  assert.equal(store.read()[0].state, "claimed");
  assert.equal(writes.mock.callCount(), 1);
  assert.equal(pending.size, 1);
  const [save] = pending;
  return { db, store, queue, calls, work, quit, pending, writes,
    unlock() { observer.raw.exec("ROLLBACK"); },
    fire() { pending.delete(save); save(); },
  };
}

for (const action of ["Stop", "close"]) {
  test(action + " cancels the original claim and retires its pending conflict save", async t => {
    const f = await blockedAnswer(t);
    f.unlock();
    if (action === "Stop") {
      f.work.at(-1).onQuitRequest();
      f.queue.answerQuit(f.queue.snapshot().quit, "stop");
    } else {
      f.queue.end();
    }
    assert.equal(f.pending.size, 0);
    f.fire(); // Even a callback already taken off the timer must be harmless.
    assert.equal(f.writes.mock.callCount(), 2);
    assert.equal(f.calls.length, 1);
    assert.equal(f.quit.mock.callCount(), action === "Stop" ? 1 : 0);
    assert.equal(f.store.read()[0].result.kind, "canceled");
  });
}

for (const result of [{ kind: "exists" }, { kind: "copied", completedBytes: 5, isShared: false }]) {
  const answer = result.kind === "exists" ? "conflict" : "copy";
  test("a second busy " + answer + " save stays uncertain and stops retrying", async t => {
    const f = await blockedAnswer(t, result);
    f.fire();
    f.unlock();
    f.fire(); // A duplicate delivery cannot turn two refusals into a third write.
    assert.deepEqual(f.writes.mock.calls.map(call => call.result), ["busy", "busy"]);
    assert.equal(f.pending.size, 0);
    assert.equal(f.store.read()[0].state, "claimed");
    assert.equal(f.calls.length, 1);
    assert.equal(!!f.work.at(-1), result.kind === "exists");
  });
}

for (const shouldQuit of [false, true]) {
  test("the last result retry stays protected " + (shouldQuit ? "when Quit arrives" : "without Quit"), async t => {
    const copied = { kind: "copied", completedBytes: 5, isShared: false };
    const f = await blockedAnswer(t, copied);
    assert.deepEqual(f.work.map(item => item?.summary), ["Copying 1 item", "Saving 1 change"]);
    if (shouldQuit) {
      f.work.at(-1).onQuitRequest();
      assert.equal(f.quit.mock.callCount(), 0);
      assert.equal(f.queue.snapshot().quit.phase, "finish");
    }
    f.unlock();
    f.fire();
    assert.deepEqual(f.store.read()[0].result, copied);
    assert.equal(f.calls.length, 1);
    assert.equal(f.work.at(-1), undefined);
    assert.equal(f.quit.mock.callCount(), Number(shouldQuit));
  });
}

test("Finish keeps the host guard until both live answers have had their last write", async t => {
  const quit = t.mock.fn();
  const { db, observer, queue, calls, work, store } = await session(t, quit);
  const copied = { kind: "copied", completedBytes: 5, isShared: false };
  const failed = { kind: "failed", code: "EIO" };
  queue.enqueue(request, binding);
  queue.enqueue({ ...request, name: "other" }, binding);
  work.at(-1).onQuitRequest();
  queue.answerQuit(queue.snapshot().quit, "finish");
  db.raw.exec("PRAGMA busy_timeout = 0");
  t.mock.timers.enable({ apis: ["setTimeout"] });
  observer.raw.exec("BEGIN IMMEDIATE");
  calls[0].finish(copied);
  await turn();
  t.mock.timers.tick(50);
  calls[1].finish(failed);
  await turn();
  observer.raw.exec("ROLLBACK");

  assert.equal(quit.mock.callCount(), 0, "early Quit");
  assert.ok(work.at(-1));
  t.mock.timers.tick(50);
  assert.deepEqual(store.read().map(row => row.result), [copied, undefined]);
  assert.equal(quit.mock.callCount(), 0);
  assert.ok(work.at(-1));
  t.mock.timers.tick(50);
  assert.deepEqual(store.read().map(row => row.result), [copied, failed]);
  assert.equal(work.at(-1), undefined);
  assert.equal(quit.mock.callCount(), 1);
  assert.equal(calls.length, 2);
});

test("Finish quits after a second busy answer without repeating the copy", async t => {
  const f = await blockedAnswer(t, { kind: "failed", code: "EIO" }, { isFinishing: true });
  assert.equal(f.quit.mock.callCount(), 0);
  f.fire();
  f.unlock();
  f.fire();
  assert.deepEqual(f.writes.mock.calls.map(call => call.result), ["busy", "busy"]);
  assert.equal(f.store.read()[0].state, "claimed");
  assert.equal(f.work.at(-1), undefined);
  assert.equal(f.quit.mock.callCount(), 1);
  assert.equal(f.calls.length, 1);
});

test("Cancel Finish leaves the delayed answer live without quitting", async t => {
  const copied = { kind: "copied", completedBytes: 5, isShared: false };
  const f = await blockedAnswer(t, copied, { isFinishing: true });
  f.queue.answerQuit(f.queue.snapshot().quit, "cancel");
  assert.equal(f.work.at(-1).summary, "Saving 1 change");
  f.unlock();
  f.fire();
  assert.deepEqual(f.store.read()[0].result, copied);
  assert.equal(f.queue.snapshot().quit, undefined);
  assert.equal(f.queue.canEnqueue, true);
  assert.equal(f.work.at(-1), undefined);
  assert.equal(f.quit.mock.callCount(), 0);
  assert.equal(f.calls.length, 1);
});

test("closing retires a delayed failure without canceling or repeating the transfer", async t => {
  const f = await blockedAnswer(t, { kind: "failed", code: "EIO" });
  f.unlock();
  f.queue.end();
  assert.equal(f.pending.size, 0);
  f.fire();
  assert.equal(f.writes.mock.callCount(), 1);
  assert.equal(f.store.read()[0].state, "claimed");
  assert.equal(f.calls.length, 1);
});

for (const change of ["batch", "attempt", "answer"]) {
  test("a delayed conflict save cannot replace another " + change, async t => {
    const f = await blockedAnswer(t);
    f.unlock();
    if (change === "batch") {
      f.db.raw.exec("UPDATE transfer_requests SET batch = 'other'");
    } else if (change === "attempt") {
      const replacement = { ...f.calls[0].request, attempt: 2 };
      f.db.raw.run("UPDATE transfer_requests SET request = ?", [JSON.stringify(replacement)]);
    } else {
      f.db.raw.exec(`UPDATE transfer_requests SET state = 'answered', result = '{"kind":"failed"}'`);
    }
    const before = f.db.get("SELECT * FROM transfer_requests");
    f.fire();
    assert.equal(f.writes.mock.calls.at(-1).result, "changed");
    f.queue.end();
    assert.deepEqual(f.db.get("SELECT * FROM transfer_requests"), before);
    assert.equal(f.calls.length, 1);
    assert.equal(f.pending.size, 0);
  });
}

test("a refused conflict save leaves the claim available for cancellation without a timer", async t => {
  const { db, store, queue, calls } = await session(t);
  queue.enqueue(request, binding);
  const writes = t.mock.method(store, "answer");
  t.mock.timers.enable({ apis: ["setTimeout"] });
  db.raw.exec("CREATE TEMP TRIGGER refuse BEFORE UPDATE ON transfer_requests BEGIN SELECT RAISE(ABORT, 'full'); END");
  calls[0].finish({ kind: "exists" });
  await turn();
  db.raw.exec("DROP TRIGGER refuse");
  t.mock.timers.tick(1000);
  assert.equal(writes.mock.callCount(), 1);
  assert.equal(store.read()[0].state, "claimed");
  queue.end();
  assert.equal(store.read()[0].result.kind, "canceled");
});

test("a reader can cancel an exact conflict during the deferred save notification", async t => {
  const f = await blockedAnswer(t);
  f.unlock();
  const stop = f.store.subscribe(() => {
    if (f.store.read()[0].result?.kind === "exists") f.queue.cancel(f.queue.snapshot().transfers[0]);
  });
  f.fire();
  stop();
  assert.equal(f.store.read()[0].result.kind, "canceled");
  assert.equal(f.calls.length, 1);
  assert.equal(f.pending.size, 0);
});

test("a refused outcome write after a move stays claimed and cannot become Retry", async t => {
  const { db, store, queue, calls } = await session(t);
  queue.enqueue({ ...request, operation: "move" }, binding);
  db.raw.exec("CREATE TRIGGER refuse BEFORE UPDATE ON transfer_requests BEGIN SELECT RAISE(ABORT, 'full'); END");
  const answer = { kind: "moved", destinationStatus: "changed" };
  calls[0].finish(answer);
  await turn();
  const row = queue.snapshot().transfers[0];
  assert.deepEqual(row.result, answer);
  queue.retry(row);
  assert.equal(calls.length, 1);
  assert.equal(store.read()[0].state, "claimed");
});

// Stop a private writer after publication before any terminal write.
// Linux also goes through the real listing, parent pins, Kit copy and
// post-check. The portable control supplies just the published fixture.
for (const native of [false, true]) {
  test((native ? "Kit Copy" : "controlled publication") + " survives a process exit before the result without replay", async t => {
    if (native) {
      if (process.platform !== "linux") return t.skip("needs Linux directory pins");
      if (!process.env.CI) {
        try { addonPath(); } catch { return t.skip("needs the Kit native module"); }
      }
    }
    const parent = process.env.FILES_TEST_ROOT ?? dir;
    await mkdir(parent, { recursive: true });
    const home = await mkdtemp(join(parent, "publication-"));
    t.after(() => rm(home, { recursive: true, force: true }));
    const dbPath = join(home, "windows.sqlite");
    const from = join(home, request.source, request.name);
    const to = join(home, request.destination, request.name);
    await mkdir(join(home, request.source));
    await mkdir(join(home, request.destination));
    await writeFile(from, "text", { flag: "wx" });
    const child = spawnSync(process.execPath, ["--input-type=module"], {
      cwd: app, encoding: "utf8", timeout: 10000,
      input: `
        import assert from "node:assert/strict";
        import { writeFileSync } from "node:fs";
        import { FolderCache } from "./src/folderCache.ts";
        import { TransferRequests } from "./src/transferRequests.ts";
        import { LiveDb, FilesWindows } from ${JSON.stringify(url)};
        const db = await LiveDb.open(${JSON.stringify(dbPath)});
        new FilesWindows(db);
        const store = new TransferRequests(db);
        const cache = new FolderCache(${JSON.stringify(home)}, undefined, undefined, undefined, undefined, store);
        const request = ${JSON.stringify(request)};
        store.answer = (attempt, result) => {
          if (result.kind === "unsupported" && !process.env.CI) process.exit(77);
          assert.equal(result.kind, "copied");
          assert.equal(store.read()[0].state, "claimed");
          process.exit(42);
        };
        if (${native}) {
          await Promise.all([cache.preload(request.source), cache.preload(request.destination)]);
          const listing = cache.get(request.source);
          const answer = await cache.startCopies({ path: request.source, listing, entries: listing.entries },
            { path: request.destination, listing: cache.get(request.destination) }, new AbortController().signal);
          if (answer.kind === "unsupported" && !process.env.CI) process.exit(77);
          assert.equal(answer.kind, "queued");
        } else {
          cache.transfers.produce = async () => {
            writeFileSync(${JSON.stringify(to)}, "text", { flag: "wx" });
            return { kind: "copied", completedBytes: 4, isShared: false };
          };
          const token = Uint8Array.of(1);
          cache.transfers.enqueue(request, { item: token, sourceParent: token, destinationParent: token });
        }
      `,
    });
    if (child.status === 77 && !process.env.CI) return t.skip("volume cannot prove identity or copy exclusively");
    assert.equal(child.status, 42, child.error?.message ?? child.stderr);
    const before = await stat(to, { bigint: true });
    const db = await LiveDb.open(dbPath);
    t.after(() => db.raw.close());
    new FilesWindows(db);
    const store = new TransferRequests(db);
    const run = t.mock.fn();
    const queue = new TransferQueue(run, undefined, undefined, store);
    await turn();
    const [saved] = store.read();
    assert.deepEqual(saved.request, { ...request, targetName: request.name, attempt: 1, id: saved.request.id });
    assert.equal(saved.isCurrentSession, false);
    assert.equal(saved.state, "claimed");
    assert.equal(saved.result, undefined);
    assert.equal(store.claim(saved.request), false);
    assert.equal(queue.snapshot().transfers.length, 0);
    assert.equal(run.mock.callCount(), 0);
    assert.deepEqual(await readdir(join(home, request.destination)), ["note"]);
    assert.equal(await readFile(from, "utf8"), "text");
    assert.equal(await readFile(to, "utf8"), "text");
    const after = await stat(to, { bigint: true });
    assert.equal(after.ino, before.ino);
    assert.equal(after.ctimeNs, before.ctimeNs);
  });
}
