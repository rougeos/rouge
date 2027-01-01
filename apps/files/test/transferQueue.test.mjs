import assert from "node:assert/strict";
import { test } from "node:test";
import { TransferQueue } from "../src/transferQueue.ts";

const binding = () => ({
  sourceParent: Uint8Array.of(1),
  item: Uint8Array.of(2),
  destinationParent: Uint8Array.of(3),
});

// Each call has its own signal, progress callback and outcome. Hold the
// promise through cancellation and keep the callback past settlement.
function controlled(host) {
  let now = 0;
  const calls = [];
  const queue = new TransferQueue((request, { binding, signal, onProgress }) => {
    const { promise, resolve, reject } = Promise.withResolvers();
    calls.push({
      request,
      binding,
      signal,
      progress(completedBytes, totalBytes, phase = "copying") {
        onProgress({ phase, completedBytes, totalBytes });
      },
      finish(result) {
        resolve(result);
        return promise;
      },
      reject,
    });
    return promise;
  }, () => now, host);
  return {
    queue,
    calls,
    advance(ms) { now += ms; },
    start: (name, operation = "copy") => queue.enqueue({ operation, source: "From", destination: "To", name }, binding()),
    row: id => queue.snapshot().transfers.find(row => row.id === id),
  };
}

const turn = () => new Promise(resolve => setImmediate(resolve));
const copied = completedBytes => ({ kind: "copied", completedBytes, isShared: false });

test("a private group follows earlier admissions once, with independent proofs, or never after shutdown", async () => {
  const { queue, calls, start, row } = controlled();
  const request = name => ({ operation: "copy", source: "From", destination: "To", name });
  const group = queue.beginGroup();
  const proof = binding();
  group.add(request("a"), proof);
  assert.deepEqual(queue.snapshot().transfers, []);
  const earlier = start("earlier");
  group.add(request("b"), proof);
  proof.sourceParent.fill(0);
  assert.deepEqual(calls.map(call => call.request.id), [earlier]);

  const [a, b] = group.admit();
  assert.equal(group.admit(), undefined);
  group.add(request("late"), proof);
  assert.deepEqual(queue.snapshot().transfers.map(job => job.id), [earlier, a, b]);
  assert.deepEqual(calls[1].binding, binding());
  calls[1].binding.item.fill(0);
  calls[1].binding.destinationParent.fill(0);
  await calls[0].finish(copied(1));
  assert.equal(calls[2].request.id, b);
  assert.deepEqual(calls[2].binding, binding());

  const late = queue.beginGroup();
  late.add(request("late"), binding());
  queue.end();
  assert.equal(late.admit(), undefined);
  await calls[1].finish(copied(2));
  await calls[2].finish({ kind: "exists" });
  assert.deepEqual(queue.snapshot().transfers.map(job => job.name), ["earlier", "a", "b"]);
  assert.deepEqual([row(earlier).completedBytes, row(a).completedBytes, row(b).phase], [1, 2, "canceled"]);
  assert.equal(calls.length, 3);
});

test("views share one operation, and closing all of them leaves two workers running and one waiting", async () => {
  const { queue, calls, advance, start, row } = controlled();
  const a = start("a");
  const b = start("b");
  const c = start("c");
  assert.equal(calls.length, 2);
  assert.equal(row(c).isQueued, true);
  assert.equal(row(c).totalBytes, undefined);

  let summary;
  let separate;
  const closeSummary = queue.subscribe(() => { summary = queue.snapshot(); });
  const rejoin = queue.subscribe(() => { separate = row(a); });
  calls[0].progress(0, 400);
  calls[1].progress(0, 200);
  advance(1_000);
  calls[0].progress(100, 400);
  calls[1].progress(25, 200);
  assert.deepEqual(summary.transfers[0], separate);
  assert.equal(separate.fraction, 0.25);
  assert.equal(summary.bytesPerSecond, 125);
  rejoin();
  calls[0].progress(100, 500);
  assert.equal(summary.transfers[0].fraction, 0.2);
  assert.equal(separate.fraction, 0.25);
  closeSummary();

  advance(2_000);
  assert.equal(queue.snapshot().bytesPerSecond, 0);
  assert.ok(calls.every(call => !call.signal.aborted));
  await calls[0].finish(copied(500));
  assert.equal(calls.length, 3);
  assert.equal(calls[2].request.id, c);
  assert.equal(row(c).isQueued, false);
  assert.deepEqual(queue.snapshot().transfers.map(item => item.id), [a, b, c]);
  assert.equal(row(a).completedBytes, 500);
  assert.equal(summary.transfers[0].completedBytes, 100);
  await calls[1].finish(copied(200));
  await calls[2].finish(copied(1));
  assert.equal(queue.snapshot().transfers.reduce((sum, item) => sum + item.completedBytes, 0), 701);
});

test("cancel still applies after newer progress, holds the slot and permits late success", async () => {
  const { queue, calls, start, row, advance } = controlled();
  const id = start("a");
  start("b");
  const waiting = start("c");
  const active = calls[0];
  active.progress(0, 40);
  const shown = row(id);
  advance(500);
  active.progress(40, 40);
  active.progress(40, 40, "finalizing");
  active.progress(41, 41);
  assert.equal(row(id).phase, "finalizing");
  queue.cancel(shown);
  queue.cancel(shown);
  queue.dismiss(shown);
  assert.equal(active.signal.aborted, true);
  assert.equal(row(id).isCanceling, true);
  assert.equal(row(id).result, undefined);
  assert.equal(row(waiting).isQueued, true);
  assert.equal(calls.length, 2);
  await active.finish(copied(40));
  assert.equal(row(id).isCanceling, false);
  assert.equal(row(id).phase, "completed");
  assert.equal(row(id).completedBytes, 40);
  assert.equal(calls.length, 3);
  active.progress(80, 100);
  queue.cancel(shown);
  assert.equal(row(id).phase, "completed");
  queue.dismiss(row(id));
  active.progress(100, 100);
  assert.equal(row(id), undefined);
});

test("cancel before start never runs, cancel mid-copy counts no unpublished bytes", async () => {
  const { queue, calls, start, row } = controlled();
  const running = start("a");
  start("b");
  const waiting = start("c");
  const last = start("d");
  queue.cancel(row(waiting));
  assert.equal(row(waiting).phase, "canceled");
  assert.equal(row(waiting).isQueued, false);
  calls[0].progress(25, 100);
  queue.cancel(row(running));
  calls[0].progress(50, 100);
  assert.equal(row(running).completedBytes, 25);
  await calls[0].finish({ kind: "canceled" });
  assert.equal(row(running).completedBytes, 0);
  assert.equal(row(running).phase, "canceled");
  assert.equal(calls.length, 3);
  assert.equal(calls[2].request.id, last);
  assert.equal(calls[1].signal.aborted, false);
});

test("Keep Both takes a new turn with a fresh attempt, even when the proposed name is taken too", async () => {
  const { queue, calls, start, row, advance } = controlled();
  const id = start("note");
  start("b");
  start("c");
  const first = calls[0];
  first.progress(0, 100);
  advance(500);
  first.progress(100, 100);
  await first.finish({ kind: "exists", sizes: { incoming: 100, existing: 60 } });
  const shown = row(id);
  assert.equal(shown.phase, "conflict");
  assert.deepEqual(shown.result.sizes, { incoming: 100, existing: 60 });
  assert.equal(shown.completedBytes, 0);
  assert.equal(calls.length, 3);
  queue.propose(shown.conflict, "note 2");
  const choice = row(id).conflict;
  queue.keepBoth(choice);
  queue.keepBoth(choice);
  queue.propose(choice, "note 3");
  queue.cancel(shown);
  assert.equal(row(id).isQueued, true);
  assert.equal(calls.length, 3);
  await calls[1].finish(copied(1));
  const next = calls[3];
  assert.deepEqual(next.request, { ...first.request, targetName: "note 2", attempt: 2 });
  assert.notEqual(next.signal, first.signal);
  next.progress(0, 100);
  first.progress(100, 100, "finalizing");
  queue.cancel(shown);
  assert.equal(next.signal.aborted, false);
  assert.equal(row(id).completedBytes, 0);
  assert.equal(row(id).bytesPerSecond, undefined);
  advance(1_000);
  next.progress(50, 100);
  assert.equal(queue.snapshot().bytesPerSecond, 50);
  assert.equal(queue.snapshot().transfers.length, 3);
  await next.finish({ kind: "exists" });
  assert.equal(row(id).result.sizes, undefined);
  queue.keepBoth(choice);
  assert.equal(calls.length, 4);
  queue.cancel(row(id));
  assert.equal(row(id).phase, "canceled");
});

test("automatic offers respect the destination and preserve byte names across concurrent choices", async () => {
  const { queue, calls, start, row } = controlled();
  const name = "\0ff2e747874";
  const north = start(name);
  const south = start(name, "move");
  const other = queue.enqueue({ operation: "copy", source: "From", destination: "Elsewhere", name }, binding());
  const later = start(name);
  for (const job of [north, south, other]) {
    await calls.find(call => call.request.id === job).finish({ kind: "exists" });
    queue.suggest(row(job).conflict);
  }
  const unrelated = row(other).conflict;
  queue.keepBoth(row(south).conflict);
  assert.equal(row(south).targetName, "\0ff20322e747874");
  assert.equal(row(north).conflict.proposal.key, "\0ff20332e747874");
  assert.equal(row(other).conflict, unrelated);
  assert.equal(unrelated.proposal.key, row(south).targetName);
  await calls.find(call => call.request.id === later).finish({ kind: "exists" });
  queue.suggest(row(later).conflict);
  assert.equal(row(later).conflict.proposal.key, "\0ff20332e747874");
  queue.keepBoth(row(north).conflict);
  assert.equal(row(later).conflict.proposal.key, "\0ff20342e747874");
  assert.equal(row(later).attempt, 1);
  assert.equal(row(other).conflict, unrelated);
});

test("a withdrawn or superseded proposal cannot return through a delayed update or confirmation", async () => {
  const { queue, calls, start, row } = controlled();
  const id = start("note");
  await calls[0].finish({ kind: "exists" });
  const shown = () => row(id).conflict;
  const initial = shown();
  queue.propose(initial, undefined);
  queue.propose(initial, "late");
  assert.equal(shown().proposal, undefined);

  queue.propose(shown(), "A");
  const first = shown();
  queue.propose(first, "B");
  const second = shown();
  queue.propose(second, "A");
  const current = shown();
  assert.deepEqual(first, current);
  assert.notEqual(first, current);
  assert.equal(Reflect.set(current.proposal, "key", "edited"), false);
  assert.equal(Reflect.set(current, "proposal", second.proposal), false);
  for (const stale of [first, second, { ...current }]) {
    queue.propose(stale, "late");
    queue.propose(stale, undefined);
    queue.keepBoth(stale);
    queue.skip(stale);
  }
  queue.propose(current, "A");
  assert.equal(shown(), current);
  queue.propose(current, undefined);
  queue.keepBoth(current);
  queue.skip(current);
  queue.propose(current, "late");
  assert.equal(shown().proposal, undefined);
  assert.equal(calls.length, 1);
  queue.propose(shown(), "A");
  const confirmed = shown();
  queue.keepBoth(confirmed);
  queue.keepBoth(confirmed);
  queue.skip(confirmed);
  assert.equal(calls.length, 2);
  assert.equal(calls[1].signal.aborted, false);
  assert.deepEqual(calls[1].request, { ...calls[0].request, attempt: 2, targetName: "A" });
  assert.equal(shown(), undefined);
});

test("cancel still applies after a proposal changes and retires it before dismissal", async () => {
  const { queue, calls, start, row } = controlled();
  const id = start("note", "move");
  await calls[0].finish({ kind: "exists" });
  const initial = row(id);
  queue.propose(initial.conflict, "different");
  const choice = row(id).conflict;
  queue.cancel(initial);
  assert.deepEqual(row(id).result, { kind: "canceled" });
  assert.equal(row(id).conflict, undefined);
  queue.propose(choice, "late");
  queue.keepBoth(choice);
  queue.dismiss(row(id));
  queue.keepBoth(choice);
  assert.equal(row(id), undefined);
  assert.equal(calls.length, 1);
});

test("Skip consumes one exact conflict, including when finishing before Quit", async () => {
  const { queue, calls, start, row, work, question, quits } = withHost();
  const id = start("note", "move");
  await calls[0].finish({ kind: "exists" });
  const choice = row(id).conflict;
  work.at(-1).onQuitRequest();
  queue.answerQuit(question(), "finish");
  assert.equal(quits(), 0);
  queue.skip(choice);
  const skipped = row(id);
  assert.equal(skipped.phase, "canceled");
  assert.deepEqual(skipped.result, { kind: "canceled", isSkipped: true });
  assert.equal(skipped.conflict, undefined);
  queue.skip(choice);
  queue.keepBoth(choice);
  queue.retry(skipped);
  assert.equal(row(id), skipped);
  assert.equal(calls.length, 1);
  assert.equal(quits(), 1);
});

test("a delayed Skip cannot turn Stop on Quit into a skipped conflict during abort", async () => {
  const { queue, calls, start, row, work, question } = withHost();
  start("running");
  const id = start("conflict");
  await calls[1].finish({ kind: "exists" });
  const choice = row(id).conflict;
  calls[0].signal.addEventListener("abort", () => queue.skip(choice));
  work.at(-1).onQuitRequest();
  queue.answerQuit(question(), "stop");
  assert.equal(calls[0].signal.aborted, true);
  assert.deepEqual(row(id).result, { kind: "canceled" });
  await calls[0].finish({ kind: "canceled" });
});

test("a producer cannot mark a stopped copy as skipped", async () => {
  const { queue, calls, start, row } = controlled();
  const id = start("note");
  queue.cancel(row(id));
  await calls[0].finish({ kind: "canceled", isSkipped: true, committedBytes: 3 });
  assert.deepEqual(row(id).result, { kind: "canceled" });
  assert.equal(row(id).completedBytes, 3);
});

test("a changed source needs an explicit retry and stale progress and actions cannot reach it", async () => {
  const { queue, calls, start, row } = controlled();
  const id = start("note");
  const initial = row(id);
  calls[0].progress(20, 20, "finalizing");
  await calls[0].finish({ kind: "sourceChanged" });
  const failed = row(id);
  assert.equal(failed.phase, "failed");
  assert.equal(failed.result.kind, "sourceChanged");
  assert.equal(failed.completedBytes, 0);
  assert.equal(calls.length, 1);
  queue.retry(failed);
  queue.retry(failed);
  queue.dismiss(failed);
  queue.cancel(initial);
  assert.equal(calls.length, 2);
  assert.equal(calls[1].signal.aborted, false);
  assert.equal(row(id).attempt, 2);
  assert.equal(row(id).phase, "discovering");
  calls[0].progress(90, 100);
  assert.equal(row(id).completedBytes, 0);
  await calls[1].finish(copied(23));
  assert.equal(row(id).completedBytes, 23);
  assert.equal(row(id).phase, "completed");
});

test("a move never starts a copy, and a shared copy and a rename have no speed", async () => {
  const { start, row, calls, queue } = controlled();
  const refused = start("a", "move");
  const moved = start("b", "move");
  assert.equal(row(moved).phase, "renaming");
  calls[1].progress(5, 10);
  assert.equal(row(moved).fraction, undefined);
  await calls[0].finish({ kind: "otherVolume" });
  assert.equal(row(refused).result.kind, "otherVolume");
  assert.equal(row(refused).phase, "failed");
  assert.equal(calls.length, 2);
  await calls[1].finish({ kind: "moved", destinationStatus: "confirmed" });
  const shared = start("c");
  await calls[2].finish({ kind: "copied", completedBytes: 0, isShared: true });
  assert.equal(row(shared).result.isShared, true);
  for (const id of [shared, moved]) {
    assert.equal(row(id).phase, "completed");
    assert.equal(row(id).totalBytes, undefined);
    assert.equal(row(id).fraction, undefined);
    assert.equal(row(id).bytesPerSecond, undefined);
  }
  assert.equal(queue.snapshot().bytesPerSecond, undefined);
});

test("noSpace identifies the side, a rejection invents no disk and both release their slots", async () => {
  const { start, row, calls } = controlled();
  const full = start("full");
  const unknown = start("unknown");
  start("next");
  start("last");
  calls[0].progress(20, 100);
  await calls[0].finish({ kind: "noSpace", side: "to" });
  assert.deepEqual(row(full).result, { kind: "noSpace", side: "to" });
  assert.equal(row(full).completedBytes, 0);
  calls[1].reject(new Error("Unavailable"));
  await Promise.resolve();
  assert.deepEqual(row(unknown).result, { kind: "failed" });
  assert.equal(calls.length, 4);
});

test("synchronous refusals drain a long queue without recursing", async () => {
  const gate = Promise.withResolvers();
  let calls = 0;
  const queue = new TransferQueue(() => {
    if (++calls <= 2) {
      return gate.promise;
    }
    throw new Error("Producer unavailable");
  });
  for (let i = 0; i < 3_000; i++) {
    queue.enqueue({ operation: "copy", source: "From", destination: "To", name: String(i) }, binding());
  }
  assert.equal(calls, 2);
  gate.resolve({ kind: "missing" });
  await gate.promise;
  assert.equal(calls, 3_000);
  assert.equal(queue.snapshot().transfers.filter(row => row.phase === "failed").length, 3_000);
});

test("a throwing view cannot interrupt progress, silence another view or change a committed result", async () => {
  const commit = Promise.withResolvers();
  const queue = new TransferQueue((request, { onProgress }) => {
    onProgress({ phase: "copying", completedBytes: 0, totalBytes: 24 });
    onProgress({ phase: "finalizing", completedBytes: 24, totalBytes: 24 });
    return commit.promise;
  });
  const phases = new Set();
  queue.subscribe(() => { throw new Error("View failed"); });
  queue.subscribe(() => phases.add(queue.snapshot().transfers[0].phase));
  queue.enqueue({ operation: "copy", source: "From", destination: "To", name: "item" }, binding());
  commit.resolve(copied(24));
  await commit.promise;
  assert.deepEqual([...phases], ["copying", "finalizing", "completed"]);
  assert.deepEqual(queue.snapshot().transfers[0].result, copied(24));
});

test("Keep Both preserves the source key and the chosen destination through a retry", async () => {
  const { queue, start, calls, row } = controlled();
  const id = start("notes");
  await calls[0].finish({ kind: "exists" });
  queue.propose(row(id).conflict, "notes 2");
  queue.keepBoth(row(id).conflict);
  await calls[1].finish({ kind: "sourceChanged" });
  queue.retry(row(id));
  assert.deepEqual(calls[2].request, { ...calls[0].request, targetName: "notes 2", attempt: 3 });
  await calls[2].finish(copied(41));
  assert.equal(row(id).phase, "completed");
  assert.equal(row(id).completedBytes, 41);
  assert.equal(queue.snapshot().transfers.length, 1);
});

test("identity bytes stay private and independent of the caller, worker and previous attempt", async () => {
  const { queue, start, calls, row } = controlled();
  start("first");
  start("second");
  const selected = { sourceParent: Buffer.of(1), item: Buffer.of(2), destinationParent: Buffer.of(3) };
  const request = { operation: "copy", source: "From/\0ff", destination: "", name: "\\xFF" };
  const id = queue.enqueue(request, selected);
  request.name = "changed";
  for (const bytes of Object.values(selected)) bytes.fill(9);
  assert.equal(row(id).isQueued, true);
  assert.equal("binding" in row(id), false);
  await calls[0].finish(copied(1));
  const first = calls[2];
  assert.deepEqual(first.binding, binding());
  assert.equal(first.request.source, "From/\0ff");
  assert.equal(first.request.name, "\\xFF");
  first.request.name = "changed";
  first.binding.item.fill(8);
  await first.finish({ kind: "exists" });
  const shown = row(id);
  shown.source = "another folder";
  queue.propose(shown.conflict, "\0fe");
  const choice = row(id).conflict;
  queue.keepBoth(choice);
  const next = calls[3];
  assert.deepEqual(next.binding, binding());
  assert.equal(next.request.name, "\\xFF");
  assert.equal(next.request.targetName, "\0fe");
  assert.equal(next.request.source, "From/\0ff");
  next.binding.destinationParent.fill(7);
  await next.finish({ kind: "failed", code: "EIO" });
  queue.retry(row(id));
  queue.keepBoth(choice);
  assert.deepEqual(calls[4].binding, binding());
  assert.equal(calls[4].request.attempt, 3);
  assert.equal(calls[4].request.targetName, "\0fe");
  assert.equal(calls.length, 5);
  await calls[4].finish(copied(8));
  assert.equal("binding" in row(id), false);
});

test("a producer comparing the selected item and pinned parents refuses a replacement on retry", async () => {
  for (const changed of ["sourceParent", "destinationParent", "item"]) {
    const current = binding();
    let starts = 0;
    const queue = new TransferQueue(async (_, { binding: expected }) => {
      if (!Buffer.from(current.sourceParent).equals(expected.sourceParent)
        || !Buffer.from(current.destinationParent).equals(expected.destinationParent)) {
        return { kind: "failed", code: "ESTALE" };
      }
      if (!Buffer.from(current.item).equals(expected.item)) return { kind: "otherItem" };
      starts++;
      return { kind: "exists" };
    });
    queue.enqueue({ operation: "copy", source: "", destination: "To", name: "note" }, current);
    const shown = () => queue.snapshot().transfers[0];
    await Promise.resolve();
    const { conflict } = shown();
    current[changed].fill(42);
    queue.propose(conflict, "note 2");
    const choice = shown().conflict;
    queue.keepBoth(choice);
    await Promise.resolve();
    assert.deepEqual(shown().result, changed === "item" ? { kind: "otherItem" } : { kind: "failed", code: "ESTALE" });
    queue.retry(shown());
    queue.keepBoth(choice);
    await Promise.resolve();
    assert.equal(shown().phase, "failed");
    assert.equal(shown().completedBytes, 0);
    assert.equal(starts, 1);
  }
});

test("no missing or empty identity can start a transfer, even after a retry", () => {
  const { queue, calls, row } = controlled();
  const request = { operation: "move", source: "", destination: "To", name: "note" };
  const incomplete = Object.keys(binding()).flatMap(key =>
    [undefined, new Uint8Array()].map(value => ({ ...binding(), [key]: value })));
  for (const selected of [undefined, ...incomplete]) {
    const id = queue.enqueue(request, selected);
    assert.equal(row(id).result.kind, "unsupported");
    queue.retry(row(id));
    assert.equal(row(id).result.kind, "unsupported");
  }
  assert.equal(calls.length, 0);
});

test("invalid keys stop before dispatch, including either parent and the Keep Both name", async () => {
  const { queue, calls, row, start } = controlled();
  const request = { operation: "copy", source: "From", destination: "To", name: "note" };
  for (const name of ["", ".", "..", "a/b", "x\0y", "bad\ud800", "\0ff00", "\0ff2f", "\0FF", "\x0061"]) {
    const id = queue.enqueue({ ...request, name }, binding());
    assert.deepEqual(row(id).result, { kind: "invalidName", name: "from" });
  }
  for (const path of ["/root", "a//b", "a/../b", "a/\0FF", "a/\ud800"]) {
    const from = queue.enqueue({ ...request, source: path }, binding());
    const to = queue.enqueue({ ...request, destination: path }, binding());
    assert.deepEqual(row(from).result, { kind: "invalidName", name: "from" });
    assert.deepEqual(row(to).result, { kind: "invalidName", name: "to" });
  }
  assert.equal(calls.length, 0);
  const id = start("note");
  await calls[0].finish({ kind: "exists" });
  for (const key of ["bad/path", "note", "\0ff2f", "bad\ud800"]) {
    queue.propose(row(id).conflict, "allowed");
    const previous = row(id).conflict;
    queue.propose(previous, key);
    assert.equal(row(id).conflict.proposal, undefined);
    queue.keepBoth(previous);
    queue.keepBoth(row(id).conflict);
  }
  assert.equal(row(id).attempt, 1);
  assert.equal(row(id).result.kind, "exists");
  assert.equal(calls.length, 1);
});

// T858 host calls belong to the queue even if no views are subscribed.
function withHost() {
  const work = [];
  let quits = 0;
  const controls = controlled({
    setUnfinishedWork(value) { work.push(value); return true; },
    quit() { quits++; },
  });
  return { ...controls, work, quits: () => quits, question: () => controls.queue.snapshot().quit };
}

test("a folder copy keeps one job through short children and a delayed last directory check", async () => {
  const { queue, calls, start, row, work, advance, question, quits } = withHost();
  const id = start("Projects");
  const walk = calls[0];
  const active = () => {
    assert.equal(queue.windowReason(new Set()), "work");
    assert.equal(work.length, 1);
    assert.equal(work[0].summary, "Copying 1 item");
    assert.equal(quits(), 0);
    assert.equal(row(id).result, undefined);
    assert.equal(row(id).fraction, undefined);
  };
  let written = 0;
  walk.progress(0);
  const shared = { kind: "copied", completedBytes: 0, isShared: true };
  for (const child of [copied(100), shared, copied(200)]) {
    advance(child.isShared ? 200 : 400);
    if (!child.isShared) {
      written += child.completedBytes;
      walk.progress(written);
    }
    active();
  }
  assert.equal(queue.snapshot().bytesPerSecond, 300);
  work[0].onQuitRequest();
  queue.answerQuit(question(), "finish");
  walk.progress(written, undefined, "finalizing");
  advance(3_000);
  active();
  assert.equal(row(id).phase, "finalizing");
  assert.equal(row(id).bytesPerSecond, undefined);
  await walk.finish(copied(written));
  assert.equal(work.at(-1), undefined);
  assert.equal(quits(), 1);
  assert.equal(row(id).fraction, 1);
  assert.equal(queue.windowReason(new Set()), undefined);
});

test("a folder copy keeps confirmed writes on a full disk and measures only new writes on Retry", async () => {
  const { queue, calls, start, row, work, advance } = withHost();
  const id = start("Projects");
  const first = calls[0];
  first.progress(0);
  advance(1_000);
  first.progress(180);
  // The first child arrived. The second wrote 80 bytes that never took their name.
  await first.finish({ kind: "noSpace", side: "to", committedBytes: 100 });
  const failed = row(id);
  assert.equal(failed.completedBytes, 100);
  assert.deepEqual(failed.result, { kind: "noSpace", side: "to" });
  assert.equal(failed.fraction, undefined);
  assert.equal(failed.bytesPerSecond, undefined);
  assert.equal(queue.windowReason(new Set()), "result");
  assert.equal(work.at(-1), undefined);
  advance(5_000);
  assert.equal(calls.length, 1);

  queue.retry(failed);
  queue.retry(failed);
  assert.equal(calls.length, 2);
  assert.equal(row(id).attempt, 2);
  assert.equal(queue.windowReason(new Set()), "work");
  first.progress(900, 900, "finalizing");
  assert.equal(row(id).completedBytes, 100);
  assert.equal(row(id).phase, "discovering");
  const retry = calls[1];
  retry.progress(0);
  assert.equal(row(id).completedBytes, 100);
  retry.progress(100);
  advance(1_000);
  retry.progress(300);
  assert.equal(row(id).bytesPerSecond, 200);
  // A final short file sent no progress before the producer finished the walk.
  await retry.finish(copied(305));
  assert.equal(row(id).completedBytes, 305);
  assert.equal(row(id).fraction, 1);
  assert.equal(work.at(-1), undefined);
});

test("a folder copy keeps earlier writes while waiting on a conflict on the first attempt or Retry", async () => {
  for (const retry of [false, true]) {
    const { queue, calls, start, row, work, advance } = withHost();
    const id = start("Projects");
    if (retry) {
      await calls[0].finish({ kind: "noSpace", side: "to", committedBytes: 40 });
      queue.retry(row(id));
    }
    const walk = calls.at(-1);
    walk.progress(180);
    await walk.finish({ kind: "exists", committedBytes: 100 });
    advance(3_000);
    assert.equal(row(id).completedBytes, 100);
    assert.equal(row(id).phase, "conflict");
    assert.deepEqual(row(id).result, { kind: "exists" });
    assert.equal(row(id).bytesPerSecond, undefined);
    assert.equal(row(id).fraction, undefined);
    assert.equal(queue.windowReason(new Set()), "work");
    assert.equal(work.at(-1).summary, "Copying 1 item");
    assert.equal(calls.length, retry ? 2 : 1);
  }
});

test("Stop keeps only committed folder writes and leaves another copy running", async () => {
  const { queue, calls, start, row, work, advance } = withHost();
  const id = start("Projects");
  const other = start("report");
  const [walk, copy] = calls;
  walk.progress(0);
  copy.progress(0);
  advance(1_000);
  walk.progress(180);
  copy.progress(30);
  queue.cancel(row(id));
  assert.equal(walk.signal.aborted, true);
  assert.equal(copy.signal.aborted, false);
  assert.equal(work.at(-1).summary, "Copying 2 items");
  await walk.finish({ kind: "canceled", committedBytes: 100 });
  walk.progress(220);
  assert.deepEqual(row(id).result, { kind: "canceled" });
  assert.equal(row(id).completedBytes, 100);
  assert.equal(row(id).bytesPerSecond, undefined);
  assert.equal(queue.snapshot().bytesPerSecond, 30);
  assert.equal(work.at(-1).summary, "Copying 1 item");
  await copy.finish(copied(50));
  assert.equal(row(other).completedBytes, 50);
  assert.equal(work.at(-1), undefined);
});

test("Stop on Quit keeps the latest committed folder writes when Retry replies with a conflict", async () => {
  const { queue, calls, start, row, work, question, quits } = withHost();
  const id = start("Projects");
  await calls[0].finish({ kind: "failed", committedBytes: 40 });
  const failed = row(id);
  queue.retry(failed);
  const retry = calls[1];
  queue.cancel(failed);
  assert.equal(retry.signal.aborted, false);
  work.at(-1).onQuitRequest();
  queue.answerQuit(question(), "stop");
  assert.equal(retry.signal.aborted, true);
  assert.equal(quits(), 0);
  // Another file arrived before the conflict, without a progress poll.
  await retry.finish({ kind: "exists", committedBytes: 100 });
  queue.retry(failed);
  assert.equal(calls.length, 2);
  assert.deepEqual(row(id).result, { kind: "canceled" });
  assert.equal(row(id).conflict, undefined);
  assert.equal(row(id).completedBytes, 100);
  assert.equal(work.at(-1), undefined);
  assert.equal(quits(), 1);
});

test("a folder copy can fail verification after the last write without a progress callback", async () => {
  const { queue, calls, start, row, work, advance } = withHost();
  const id = start("Projects");
  await calls[0].finish({ kind: "failed", side: "to", code: "ESTALE", committedBytes: 305 });
  assert.equal(row(id).phase, "failed");
  assert.equal(row(id).completedBytes, 305);
  assert.equal(row(id).fraction, undefined);
  assert.equal(work.at(-1), undefined);
  assert.equal(queue.windowReason(new Set()), "result");

  queue.retry(row(id));
  calls[1].progress(305, undefined, "finalizing");
  advance(2_000);
  assert.equal(queue.windowReason(new Set()), "work");
  assert.equal(row(id).fraction, undefined);
  assert.equal(row(id).bytesPerSecond, undefined);
  await calls[1].finish({ kind: "failed", side: "to", code: "ESTALE" });
  assert.equal(row(id).completedBytes, 305);
  assert.equal(queue.windowReason(new Set()), "result");
  assert.equal(work.at(-1), undefined);
});

test("uncovered work and conflicts take priority over results that can be dismissed", async () => {
  const { queue, calls, start, row, work } = withHost();
  const reason = (...visible) => queue.windowReason(new Set(visible));
  const failed = start("one", "move");
  await calls[0].finish({ kind: "otherVolume" });
  assert.equal(reason(), "result");
  assert.equal(work.at(-1), undefined);
  const active = start("two");
  assert.equal(reason(), "work");
  assert.equal(reason(active), "result");
  assert.equal(reason(active, failed), undefined);
  await calls[1].finish({ kind: "exists" });
  assert.equal(reason(), "work");
  assert.equal(work.at(-1).summary, "Copying 1 item");
  queue.cancel(row(active));
  assert.equal(reason(), "result");
  assert.equal(work.at(-1), undefined);
  queue.dismiss(row(failed));
  assert.equal(reason(), undefined);
});

test("an uncertain move is a result, never a retry or a reason to hold Quit", async () => {
  for (const destinationStatus of ["confirmed", "changed", "unverified"]) {
    const { queue, calls, start, row, work, question } = withHost();
    const id = start("one", "move");
    const ask = work.at(-1).onQuitRequest;
    await calls[0].finish({ kind: "moved", destinationStatus });
    assert.equal(queue.windowReason(new Set()), destinationStatus === "confirmed" ? undefined : "result");
    assert.equal(queue.windowReason(new Set([id])), undefined);
    assert.equal(work.at(-1), undefined);
    ask();
    assert.equal(question(), undefined);
    queue.retry(row(id));
    assert.equal(calls.length, 1);
    queue.end();
    assert.equal(queue.windowReason(new Set()), undefined);
  }
});

test("each edit needs its own permission before writing, including a retry after an exception", async t => {
  const write = t.mock.fn(async () => "confirmed");
  const answers = [new Error("unavailable"), true, false];
  const { queue } = controlled({
    setUnfinishedWork(work) {
      if (!work) {
        return true;
      }
      const answer = answers.shift();
      if (answer instanceof Error) {
        throw answer;
      }
      return answer;
    },
    quit: assert.fail,
  });
  await assert.rejects(queue.runEdit(write), /unavailable/);
  assert.equal(write.mock.callCount(), 0);
  assert.equal(await queue.runEdit(write), "confirmed");
  await assert.rejects(queue.runEdit(write), /quitting/);
  await assert.rejects(queue.runEdit(write), /quitting/);
  assert.equal(write.mock.callCount(), 1);
  assert.equal(queue.canEnqueue, false);
});

for (const choice of ["finish", "stop", "cancel"]) {
  test("two edits and a copy share the report through " + choice + " on Quit", async () => {
    const { queue, calls, start, work, question, quits } = withHost();
    const first = Promise.withResolvers();
    const last = Promise.withResolvers();
    const edit = queue.runEdit(() => first.promise);
    start("private");
    const other = queue.runEdit(() => last.promise);
    assert.deepEqual(work.map(value => value.summary), ["Saving 1 change", "Saving 2 changes", "Saving 3 changes"]);
    work.at(-1).onQuitRequest();
    assert.equal(question().phase, "question");
    queue.answerQuit(question(), choice);
    if (choice !== "cancel") {
      await assert.rejects(queue.runEdit(assert.fail), /quitting/);
    }
    first.reject(new Error("write failed"));
    await assert.rejects(edit, /write failed/);
    assert.equal(work.at(-1).summary, "Saving 2 changes");
    assert.equal(calls[0].signal.aborted, choice === "stop");
    await calls[0].finish(copied(1));
    assert.equal(work.at(-1).summary, "Saving 1 change");
    assert.equal(quits(), 0);
    last.resolve("confirmed");
    assert.equal(await other, "confirmed");
    assert.equal(work.at(-1), undefined);
    assert.equal(quits(), Number(choice !== "cancel"));
  });
}

test("Quit reuses one question and only publishes the operation and count", async () => {
  const { queue, calls, start, work, quits, question } = withHost();
  start("private.pdf");
  assert.equal(work.at(-1).summary, "Copying 1 item");
  const request = work.at(-1).onQuitRequest;
  request();
  const first = question();
  request();
  assert.equal(question(), first);
  assert.equal(first.phase, "question");
  start("secret.jpg", "move");
  start("more");
  assert.equal(work.at(-1).summary, "Transferring 3 items");
  queue.answerQuit(first, "cancel");
  assert.equal(question(), undefined);
  request();
  const second = question();
  queue.answerQuit(first, "stop");
  assert.equal(question(), second);
  queue.answerQuit(second, "finish");
  assert.equal(question().phase, "finish");
  assert.equal(start("declined"), undefined);
  queue.answerQuit(question(), "cancel");
  assert.equal(question(), undefined);
  await calls[0].finish(copied(50));
  await calls[2].finish({ kind: "failed" });
  assert.equal(work.at(-1).summary, "Moving 1 item");
  await calls[1].finish({ kind: "moved", destinationStatus: "confirmed" });
  assert.equal(work.at(-1), undefined);
  request();
  assert.equal(question(), undefined);
  assert.equal(quits(), 0);
});

test("Finish Then Quit drains queued work, waits for a conflict and the final commit, then quits once", async () => {
  const { queue, calls, start, row, work, quits, question } = withHost();
  const conflict = start("a");
  start("b");
  start("c");
  const request = work.at(-1).onQuitRequest;
  request();
  queue.answerQuit(question(), "finish");
  request();
  assert.equal(question().phase, "finish");
  await calls[0].finish({ kind: "exists" });
  await calls[1].finish(copied(5));
  await calls[2].finish(copied(5));
  assert.equal(work.at(-1).summary, "Copying 1 item");
  assert.equal(quits(), 0);
  queue.propose(row(conflict).conflict, "a 2");
  queue.keepBoth(row(conflict).conflict);
  calls[3].progress(20, 20, "finalizing");
  assert.equal(quits(), 0);
  await calls[3].finish(copied(20));
  assert.equal(quits(), 1);
  assert.equal(work.at(-1), undefined);
  request();
  assert.equal(start("after"), undefined);
  queue.dismiss(row(conflict));
  assert.equal(quits(), 1);
});

test("Stop blocks dispatch before abort, retires waiting jobs and conflicts, and trusts a late commit", async () => {
  const { queue, calls, start, row, work, quits, question } = withHost();
  const conflict = start("a");
  const moving = start("b", "move");
  const copying = start("c");
  const waiting = start("d");
  await calls[0].finish({ kind: "exists" });
  queue.propose(row(conflict).conflict, "a 2");
  const choice = row(conflict).conflict;
  const request = work.at(-1).onQuitRequest;
  let admission = "not called";
  calls[1].signal.addEventListener("abort", () => {
    admission = start("late");
    request();
    queue.keepBoth(choice);
    calls[1].finish({ kind: "moved", destinationStatus: "unverified" });
  });
  request();
  queue.answerQuit(question(), "stop");
  assert.equal(admission, undefined);
  assert.equal(calls[2].signal.aborted, true);
  assert.equal(row(conflict).phase, "canceled");
  assert.deepEqual(row(conflict).result, { kind: "canceled" });
  assert.equal(row(waiting).phase, "canceled");
  assert.equal(work.at(-1).summary, "Transferring 2 items");
  await Promise.resolve();
  assert.equal(row(moving).phase, "completed");
  assert.equal(row(moving).result.destinationStatus, "unverified");
  queue.retry(row(moving));
  assert.equal(quits(), 0);
  await calls[2].finish({ kind: "exists" });
  assert.equal(row(copying).phase, "canceled");
  assert.equal(calls.length, 3);
  assert.equal(quits(), 1);
  assert.equal(work.at(-1), undefined);
});

test("termination supersedes an unanswered Quit immediately without a second quit or a late decision", async () => {
  const { queue, calls, start, row, work, quits, question } = withHost();
  const active = start("a");
  start("b");
  const waiting = start("c");
  const request = work.at(-1).onQuitRequest;
  request();
  const stale = question();
  queue.end();
  queue.end();
  assert.ok(calls.every(call => call.signal.aborted));
  assert.equal(row(waiting).phase, "canceled");
  assert.equal(start("late"), undefined);
  queue.answerQuit(stale, "finish");
  request();
  const updates = work.length;
  await calls[0].finish(copied(42));
  await calls[1].finish({ kind: "exists" });
  assert.equal(row(active).phase, "completed");
  assert.equal(calls.length, 2);
  assert.equal(quits(), 0);
  assert.equal(work.length, updates);
  assert.equal(question().phase, "ended");
});

test("a conflict alone blocks Finish, and an unanswered question expires when work ends", async () => {
  const { queue, calls, start, row, work, quits, question } = withHost();
  start("first");
  work.at(-1).onQuitRequest();
  const expired = question();
  await calls[0].finish(copied(1));
  assert.equal(question(), undefined);
  assert.equal(quits(), 0);
  const next = start("next");
  await calls[1].finish({ kind: "exists" });
  work.at(-1).onQuitRequest();
  queue.answerQuit(expired, "stop");
  assert.equal(row(next).phase, "conflict");
  queue.answerQuit(question(), "finish");
  assert.equal(quits(), 0);
  queue.cancel(row(next));
  assert.equal(quits(), 1);
});

test("refusal before a batch starts none, later refusal retains the ids and a late commit", async () => {
  const selection = ["a", "b", "c"].map(name => ({
    request: { operation: "copy", source: "", destination: "To", name }, binding: binding(),
  }));
  for (const allow of [0, 1, 2]) {
    let asks = 0;
    const { queue, calls, row } = controlled({
      setUnfinishedWork() { return ++asks <= allow; },
      quit: assert.fail,
    });
    const ids = queue.enqueueAll(selection);
    assert.equal(calls.length, allow);
    if (!allow) {
      assert.equal(ids, undefined);
    } else {
      assert.equal(ids.length, 3);
      await calls[0].finish(copied(5));
      assert.equal(row(ids[0]).phase, "completed");
      if (allow === 2) await calls[1].finish({ kind: "canceled" });
      assert.equal(row(ids[2]).phase, "canceled");
    }
    assert.equal(asks, allow + 1);
    assert.equal(queue.windowReason(new Set()), undefined);
    assert.equal(queue.snapshot().quit.phase, "ended");
  }
});

test("a failed announcement leaves waiting jobs retryable without stopping an active job", async () => {
  for (const hasActive of [false, true]) {
    let broken = false;
    const { queue, calls, start, row } = controlled({
      setUnfinishedWork() {
        if (broken) throw new Error("unavailable");
        return true;
      },
      quit: assert.fail,
    });
    const active = hasActive && start("active");
    broken = true;
    const ids = queue.enqueueAll(["one", "two"].map(name => ({
      request: { operation: "copy", source: "", destination: "To", name }, binding: binding(),
    })));
    assert.equal(calls.length, Number(hasActive));
    assert.deepEqual(ids.map(id => row(id).phase), ["failed", "failed"]);
    assert.equal(queue.windowReason(new Set()), hasActive ? "work" : "result");
    broken = false;
    queue.retry(row(ids[0]));
    assert.equal(calls.at(-1).request.id, ids[0]);
    assert.equal(calls.at(-1).request.attempt, 2);
    if (active) {
      assert.equal(calls[0].signal.aborted, false);
      await calls[0].finish(copied(4));
      assert.equal(row(active).phase, "completed");
    }
    await calls.at(-1).finish(copied(5));
    assert.equal(row(ids[0]).phase, "completed");
    assert.equal(row(ids[1]).phase, "failed");
    assert.equal(queue.windowReason(new Set()), "result");
    assert.equal(queue.windowReason(new Set([ids[1]])), undefined);
  }
});

test("a failed summary or clear preserves commits and cannot swallow the next Quit", async () => {
  for (const persistent of [false, true]) {
    let ask, quits = 0, clears = 0, broken = false;
    const { calls, start, row } = controlled({
      setUnfinishedWork(work) {
        if (!work) clears++;
        if (broken && (work || persistent || clears === 1)) throw new Error("unavailable");
        ask = work?.onQuitRequest;
        return true;
      },
      quit() { quits++; },
    });
    const first = start("one");
    const second = start("two");
    broken = true;
    await calls[0].finish(copied(5));
    assert.equal(calls[1].signal.aborted, false);
    await calls[1].finish(copied(4));
    assert.equal(clears, 2);
    if (persistent) ask();
    else assert.equal(ask, undefined);
    assert.equal(quits, Number(persistent));
    assert.equal(row(first).phase, "completed");
    assert.equal(row(second).phase, "completed");
  }
});

test("each Keep Both and retry needs a fresh answer, even for the same count", async () => {
  for (const kind of ["exists", "failed"]) {
    const summaries = [];
    const { queue, calls, start, row } = controlled({
      setUnfinishedWork(work) {
        if (!work) return true;
        summaries.push(work.summary);
        return summaries.length === 1;
      },
      quit: assert.fail,
    });
    const id = start("private");
    await calls[0].finish({ kind });
    if (kind === "exists") {
      queue.propose(row(id).conflict, "other");
      queue.keepBoth(row(id).conflict);
    } else queue.retry(row(id));
    assert.deepEqual(summaries, ["Copying 1 item", "Copying 1 item"]);
    assert.equal(calls.length, 1);
    assert.equal(row(id).phase, "canceled");
  }
});

test("a job canceled inside its announcement cannot pass the answer to a replacement", async () => {
  const summaries = [];
  const { queue, calls, start, row } = controlled({
    setUnfinishedWork(work) {
      summaries.push(work?.summary);
      if (summaries.length === 1) {
        queue.cancel(queue.snapshot().transfers[0]);
        start("replacement");
      }
      return true;
    },
    quit: assert.fail,
  });
  const id = start("first");
  assert.equal(row(id).phase, "canceled");
  assert.deepEqual(summaries, ["Copying 1 item", "Copying 1 item"]);
  assert.deepEqual(calls.map(call => call.request.name), ["replacement"]);
  await calls[0].finish(copied(1));
  assert.equal(summaries.at(-1), undefined);
});

test("a producer enqueueing another job cannot lend it its own answer", async () => {
  const events = [];
  const gate = Promise.withResolvers();
  const start = name => queue.enqueue({ operation: "copy", source: "", destination: "To", name }, binding());
  const queue = new TransferQueue(({ name }) => {
    events.push(name);
    if (name === "first") start("second");
    return gate.promise;
  }, () => 0, {
    setUnfinishedWork(work) {
      events.push(work.summary);
      return events.length === 1;
    },
    quit: assert.fail,
  });
  const id = start("first");
  assert.deepEqual(events, ["Copying 1 item", "first", "Copying 2 items"]);
  gate.resolve(copied(1));
  await gate.promise;
  assert.equal(queue.snapshot().transfers[0].id, id);
  assert.deepEqual(queue.snapshot().transfers.map(row => row.phase), ["completed", "canceled"]);
});

test("a failed Quit leaves the empty queue available without repeating a committed job", async () => {
  let ask;
  const { queue, start, calls, row } = controlled({
    setUnfinishedWork(work) { ask = work?.onQuitRequest; return true; },
    quit() { throw new Error("host unavailable"); },
  });
  const first = start("first");
  ask();
  queue.answerQuit(queue.snapshot().quit, "finish");
  await calls[0].finish(copied(1));
  assert.equal(row(first).phase, "completed");
  assert.equal(queue.snapshot().quit, undefined);
  const next = start("next");
  assert.equal(calls[1].request.id, next);
  await calls[1].finish(copied(1));
});

test("the first notification can request Quit and cancel one job from a complete selection", async () => {
  const { queue, calls, work, quits, question } = withHost();
  const selection = ["first", "second", "third", "last"].map(name => ({
    request: { operation: "copy", source: "", destination: "To", name }, binding: binding(),
  }));
  const snapshots = [];
  queue.subscribe(() => {
    const shown = queue.snapshot().transfers;
    snapshots.push(shown);
    if (snapshots.length === 1) {
      work.at(-1).onQuitRequest();
      queue.answerQuit(question(), "finish");
      queue.cancel(shown[2]);
    }
  });
  const ids = queue.enqueueAll(selection);
  assert.deepEqual(snapshots[0].map(job => job.id), ids);
  assert.deepEqual(snapshots[0].map(job => job.isQueued), [false, false, true, true]);
  assert.equal(snapshots.at(-1)[2].result.kind, "canceled");
  assert.deepEqual(work.map(entry => entry.summary), ["Copying 4 items", "Copying 4 items", "Copying 3 items"]);
  assert.equal(question().phase, "finish");
  assert.equal(queue.enqueueAll(selection), undefined);
  assert.equal(calls.length, 2);
  await calls[0].finish(copied(1));
  assert.equal(calls[2].request.name, "last");
  await calls[1].finish(copied(2));
  await calls[2].finish(copied(3));
  assert.equal(quits(), 1);
  assert.ok(snapshots.every(snapshot => snapshot.length === 4));
});

test("queued and completed rows stay stable across progress while active rates follow each read", async () => {
  const { queue, start, calls, advance, row } = controlled();
  const first = start("first");
  const second = start("second");
  const third = start("third");
  const fourth = start("fourth");
  const waiting = row(third);
  const later = row(fourth);
  assert.equal(row(third), waiting);
  assert.equal(Reflect.set(waiting, "isQueued", false), false);
  await calls[0].finish(copied(10));
  const completed = row(first);
  assert.notEqual(row(third), waiting);
  assert.equal(waiting.isQueued, true);
  assert.equal(row(third).isQueued, false);
  assert.equal(Reflect.set(completed.result, "kind", "failed"), false);
  calls[1].progress(0, 200);
  advance(1_000);
  let measured;
  let stalled;
  const offFirst = queue.subscribe(() => {
    measured = row(second);
    advance(2_000);
  });
  const offSecond = queue.subscribe(() => { stalled = queue.snapshot(); });
  calls[1].progress(120, 200);
  offFirst();
  offSecond();
  assert.equal(measured.bytesPerSecond, 120);
  assert.equal(stalled.bytesPerSecond, 0);
  assert.equal(row(second).bytesPerSecond, 0);
  assert.equal(measured.bytesPerSecond, 120);
  assert.equal(row(first), completed);
  assert.equal(row(fourth), later);
  queue.cancel(later);
  assert.equal(row(fourth).result.kind, "canceled");
  assert.equal(later.isQueued, true);
  assert.equal("binding" in completed, false);
  await calls[1].finish(copied(200));
  await calls[2].finish(copied(20));
});

test("a second reader sees nested conflict, cancel, Quit and dismissal actions immediately", async () => {
  const { queue, start, calls, work, question, row } = withHost();
  const a = start("a");
  const b = start("b");
  const c = start("c");
  await calls[0].finish(copied(10));
  const completed = row(a);
  const running = row(c);
  let conflict;
  const seen = [];
  let sameResult;
  queue.subscribe(() => {
    const item = row(b);
    if (conflict || item.result?.kind !== "exists") return;
    conflict = item;
    sameResult = row(b).result;
    queue.propose(item.conflict, "other");
    queue.keepBoth(row(b).conflict);
    queue.cancel(item);
    queue.cancel(running);
    work.at(-1).onQuitRequest();
    queue.dismiss(completed);
  });
  queue.subscribe(() => seen.push(queue.snapshot()));
  const result = { kind: "exists", sizes: { incoming: 50, existing: 20 } };
  await calls[1].finish(result);
  assert.equal(conflict.result, sameResult);
  result.sizes.incoming = 15;
  assert.equal(Reflect.set(conflict.result.sizes, "incoming", 100), false);
  assert.equal(conflict.result.sizes.incoming, 50);
  assert.equal(conflict.attempt, 1);
  assert.equal(calls.length, 4);
  assert.equal(calls[3].signal.aborted, false);
  assert.equal(running.isCanceling, false);
  assert.equal(seen[0].transfers[1].conflict.proposal.key, "other");
  assert.equal(seen[1].transfers[0], completed);
  assert.equal(seen[1].transfers[2].isCanceling, false);
  assert.ok(seen[2].transfers[2].isCanceling);
  assert.equal(seen[3].quit, question());
  assert.equal(seen[3].transfers.length, 3);
  assert.equal(seen.length, 6);
  for (const snapshot of seen.slice(-2)) {
    assert.deepEqual(snapshot.transfers.map(job => job.id), [b, c]);
    assert.equal(snapshot.transfers[0].attempt, 2);
    assert.equal(snapshot.transfers[1].isCanceling, true);
    assert.equal(snapshot.quit.phase, "question");
  }
  queue.answerQuit(question(), "cancel");
  await calls[2].finish({ kind: "canceled" });
  await calls[3].finish(copied(50));
});

test("a tick between slow writes updates the combined rate without counting the other copy’s first poll", async () => {
  const { queue, start, calls, advance } = controlled();
  const mib = 1 << 20;
  start("slow");
  start("fast");
  // Two T914 traces. Kit reports zero and the first nonzero count at the
  // same poll. Only later bytes have a measured interval.
  advance(100);
  calls[0].progress(0, 24 * mib);
  calls[1].progress(0, 48 * mib);
  calls[1].progress(2 * mib, 48 * mib);
  for (const [elapsed, job, count] of [
    [300, 1, 8], [100, 0, 1], [200, 0, 2], [100, 1, 18], [100, 0, 3], [200, 0, 4],
  ]) {
    advance(elapsed);
    calls[job].progress(count * mib, (job === 0 ? 24 : 48) * mib);
  }
  const first = queue.snapshot();
  assert.equal(first.transfers[0].bytesPerSecond, 4 * mib);
  assert.equal(first.transfers[1].bytesPerSecond, undefined);
  assert.equal(first.bytesPerSecond, undefined);
  advance(100);
  calls[1].progress(24 * mib, 48 * mib);
  const next = queue.snapshot();
  assert.equal(next.transfers[0].bytesPerSecond, 4 * mib * 1_000 / 1_100);
  assert.equal(next.transfers[1].bytesPerSecond, 20 * mib);
  assert.equal(next.bytesPerSecond, next.transfers[0].bytesPerSecond + 20 * mib);
  assert.equal(next.transfers[1].fraction, 0.5);
  await calls[0].finish(copied(24 * mib));
  await calls[1].finish(copied(48 * mib));
});

test("what was pasted is told once everything has ended, and a taken name has not", async () => {
  const { queue, calls, start, row } = controlled();
  const quick = start("quick");
  const taken = start("taken");
  let told;
  void queue.whenCopied([quick, taken]).then(names => { told = names; });
  await calls[0].finish(copied(1));
  await calls[1].finish({ kind: "exists" });
  // The finished row is cleared while the other one still asks.
  queue.clearFinished([row(quick)]);
  await turn();
  assert.equal(told, undefined);
  queue.suggest(row(taken).conflict);
  queue.keepBoth(row(taken).conflict);
  await turn();
  assert.equal(told, undefined);
  await calls[2].finish(copied(1));
  await turn();
  assert.deepEqual(told, ["quick", "taken 2"]);
});

for (const [said, answer] of [
  ["a failure", queue => queue.calls[0].finish({ kind: "failed" })],
  ["Skip", async f => {
    await f.calls[0].finish({ kind: "exists" });
    f.queue.skip(f.queue.snapshot().transfers[0].conflict);
  }],
  ["Quit at a taken name", async f => {
    await f.calls[0].finish({ kind: "exists" });
    f.queue.end();
  }],
]) {
  test(`after ${said} nothing is said to have been pasted`, async () => {
    const f = controlled();
    const id = f.start("a");
    const told = f.queue.whenCopied([id]);
    await answer(f);
    assert.deepEqual(await told, []);
  });
}
