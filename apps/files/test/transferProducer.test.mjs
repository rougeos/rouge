import assert from "node:assert/strict";
import { fstatSync, statSync, writeFileSync } from "node:fs";
import { link, mkdir, mkdtemp, open, readFile, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { identifyEntries } from "@rouge-kit/fs";
import { addonPath } from "@rouge-kit/react/addon";
import { sourceMoves, transferProducer } from "../src/transferProducer.ts";
import { FolderCache } from "../src/folderCache.ts";
import { folderRows } from "../src/folderRows.ts";
import { TransferQueue } from "../src/transferQueue.ts";

const request = { operation: "copy", source: "Work", destination: "Archive", name: "note" };
const move = { ...request, operation: "move" };
const copied = { kind: "copied", completedBytes: 4, isShared: false, notKept: [] };
const canceled = { kind: "canceled" };
const row = (queue, index = 0) => queue.snapshot().transfers[index];

async function until(read) {
  for (let i = 0; i < 500; i++) {
    const value = read();
    if (value) return value;
    await delay(10);
  }
  assert.fail("Timed out waiting for a transfer");
}

async function folders(t) {
  const build = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(build, { recursive: true });
  const home = await mkdtemp(join(build, "files-copy-"));
  t.after(() => rm(home, { recursive: true, force: true }));
  const from = join(home, request.source);
  const to = join(home, request.destination);
  await mkdir(from);
  await mkdir(to);
  await writeFile(join(from, request.name), "text");
  return { home, from, to };
}

// The Kit wrappers and all handles are real. Only the native host is
// controlled. Replaced objects stay in this fixture under another name.
async function controlled(t, refresh, now) {
  const { home, from, to } = await folders(t);
  const token = info => Buffer.from(String(info.ino));
  const binding = {
    sourceParent: token(statSync(from)), destinationParent: token(statSync(to)),
    item: token(statSync(join(from, request.name))),
  };
  const pins = [];
  const changed = [];
  const calls = [];
  const host = {
    NativeCopyControl: class {
      stopped = false;
      cancel() { this.stopped = true; }
      progress() { return { phase: "finalizing", completedBytes: 4, totalBytes: 4 }; }
    },
    identifyEntries(fd, bytes) {
      const identities = token(fstatSync(fd));
      if (bytes?.length) {
        return { kinds: [0, 0], values: [identities.length, binding.item.length],
          identities: Buffer.concat([identities, binding.item]) };
      }
      return { kinds: Uint8Array.of(0), values: Uint32Array.of(identities.length), identities };
    },
    moveWithoutReplacing(source, name, item, target, targetName) {
      return host.dispatch(source, name, item, target, targetName);
    },
    copyWithoutReplacing(source, name, item, target, targetName, control) {
      return host.dispatch(source, name, item, target, targetName, control);
    },
    itemAt: () => token(statSync(join(from, request.name))),
    dispatch(source, name, item, target, targetName, control) {
      const answer = Promise.withResolvers();
      calls.push({ source, name, item, target, targetName, control, finish: answer.resolve });
      if (Buffer.compare(item, host.itemAt(name)) !== 0) {
        answer.resolve({ kind: "otherItem" });
      }
      return answer.promise;
    },
  };
  const previous = globalThis.__kitHost;
  globalThis.__kitHost = host;
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  const queue = new TransferQueue(transferProducer(async path => {
    const handle = await open(join(home, path), "r");
    pins.push(handle);
    return handle;
  }, async (...edit) => {
    changed.push(edit);
    return refresh?.();
  }, sourceMoves(), cache.currentStamp.bind(cache)), now);
  t.after(() => {
    globalThis.__kitHost = previous;
    for (const call of calls) call.finish(canceled);
    assert.ok(pins.every(handle => handle.fd === -1));
  });
  return { home, from, to, binding, queue, host, pins, changed, calls };
}

for (const action of [request, move]) {
  test("a replaced file cannot take the original item’s place in a queued " + action.operation, async t => {
    const { queue, binding, from, calls, changed } = await controlled(t);
    queue.enqueue(request, binding);
    queue.enqueue(request, binding);
    queue.enqueue(action, binding);
    await until(() => calls[1]);
    assert.ok(row(queue, 2).isQueued);
    await rename(join(from, "note"), join(from, "old"));
    await writeFile(join(from, "note"), "new");
    calls[0].finish(canceled);
    calls[1].finish(canceled);
    await until(() => queue.snapshot().transfers.every(entry => entry.result));
    assert.deepEqual(row(queue, 2).result, { kind: "otherItem" });
    assert.deepEqual(Buffer.from(calls[2].item), binding.item);
    assert.deepEqual(changed, []);
  });

  for (const swap of ["source", "destination", "item"]) {
    test(action.operation + " Keep Both refuses a different " + swap, async t => {
      const { queue, binding, from, to, calls, changed } = await controlled(t);
      queue.enqueue(action, binding);
      (await until(() => calls[0])).finish({ kind: "exists", incoming: 4, existing: 2 });
      const conflict = await until(() => row(queue).result);
      assert.equal(conflict.kind, "exists");
      if (action === request) assert.deepEqual(conflict.sizes, { incoming: 4, existing: 2 });
      const path = swap === "item" ? join(from, "note") : swap === "source" ? from : to;
      await rename(path, path + "-old");
      if (swap === "item") await writeFile(path, "new");
      else await mkdir(path);
      queue.propose(row(queue).conflict, "note copy");
      queue.keepBoth(row(queue).conflict);
      const result = await until(() => row(queue).result);
      if (swap === "item") {
        assert.deepEqual(result, { kind: "otherItem" });
        assert.equal(calls[1].targetName.toString(), "note copy");
      } else {
        assert.deepEqual(result, { kind: "failed", side: swap === "source" ? "from" : "to", code: "ESTALE" });
        assert.equal(calls.length, 1);
      }
      assert.deepEqual(changed, []);
    });
  }
}

test("missing proof or a missing target prevents a copy", async t => {
  const { queue, binding, host, calls, to } = await controlled(t);
  host.identifyEntries = () => ({ kinds: [3], values: [0], identities: Buffer.alloc(0) });
  queue.enqueue(request, binding);
  assert.deepEqual(await until(() => row(queue).result), { kind: "unsupported" });
  await rename(to, to + "-old");
  queue.retry(row(queue));
  assert.deepEqual(await until(() => row(queue).result), { kind: "failed", code: "ENOENT", side: "to" });
  assert.equal(calls.length, 0);
});

for (const action of [request, move]) {
  test("cancel while checking parents never starts the " + action.operation, async t => {
    const { queue, binding, host, calls, pins } = await controlled(t);
    const gate = Promise.withResolvers();
    const identify = host.identifyEntries;
    host.identifyEntries = async fd => { await gate.promise; return identify(fd); };
    queue.enqueue(action, binding);
    await until(() => pins.length === 2);
    queue.cancel(row(queue));
    gate.resolve();
    assert.deepEqual(await until(() => row(queue).result), canceled);
    assert.equal(calls.length, 0);
  });
}

test("a submitted Move reserves the exact source through Cancel, then allows Retry", async t => {
  const { queue, binding, calls } = await controlled(t);
  const raw = { ...move, name: "\0ff" };
  queue.enqueue(raw, binding);
  const held = await until(() => calls[0]);
  queue.cancel(row(queue));
  queue.enqueue(raw, { ...binding, item: Buffer.of(9) });
  const refused = await until(() => row(queue, 1).result);
  assert.deepEqual(refused, { kind: "failed", code: "EBUSY" });
  assert.equal(calls.length, 1);

  // A literal escape and another name for the same item stay independent.
  queue.enqueue({ ...move, name: "\\xFF" }, binding);
  const literal = await until(() => calls[1]);
  assert.equal(literal.name.toString(), "\\xFF");
  literal.finish({ kind: "missing" });
  queue.enqueue({ ...request, name: raw.name }, binding);
  const copy = await until(() => calls[2]);
  assert.ok(copy.control);
  copy.finish(copied);
  held.finish({ kind: "exists" });
  await until(() => queue.snapshot().transfers.every(entry => entry.result));
  assert.deepEqual(row(queue).result, canceled);
  assert.deepEqual(row(queue, 3).result, copied);

  queue.retry(row(queue, 1));
  assert.deepEqual(await until(() => row(queue, 1).result), { kind: "otherItem" });
  assert.deepEqual([...calls[3].name], [255]);
  assert.deepEqual([...calls[3].item], [9]);
});

test("Kit's first poll can give zero and a count together, without a measured interval", async t => {
  t.mock.timers.enable({ apis: ["setInterval"] });
  let now = 0;
  const { queue, binding, calls } = await controlled(t, undefined, () => now);
  queue.enqueue(request, binding);
  await until(() => calls[0]);
  queue.enqueue(request, binding);
  await until(() => calls.length === 2);
  const step = 16 << 20;
  const count = completedBytes => ({ phase: "copying", completedBytes, totalBytes: 8 * step });
  calls[0].control.progress = () => count(0);
  calls[1].control.progress = () => count(step);
  now = 5_000;
  t.mock.timers.tick(100);
  assert.equal(row(queue, 1).fraction, 1 / 8);
  now++;
  assert.equal(row(queue, 1).bytesPerSecond, undefined);
  now = 6_500;
  assert.equal(row(queue, 1).bytesPerSecond, undefined);
  calls[0].control.progress = () => count(step);
  t.mock.timers.tick(100);
  assert.equal(row(queue).bytesPerSecond, step * 1_000 / 1_500);
  assert.equal(queue.snapshot().bytesPerSecond, undefined);
  now = 7_000;
  calls[1].control.progress = () => count(2 * step);
  t.mock.timers.tick(100);
  assert.equal(row(queue, 1).bytesPerSecond, step / 2);
  assert.equal(queue.snapshot().bytesPerSecond, step);
  now = 9_000;
  assert.equal(queue.snapshot().bytesPerSecond, 0);
  for (const call of calls) call.finish(canceled);
  await until(() => queue.snapshot().transfers.every(item => item.result));
});

test("exact byte names, progress, cancellation and late publication", async t => {
  const { queue, binding, calls, changed } = await controlled(t);
  const seen = new Set();
  queue.subscribe(() => seen.add(row(queue).phase));
  queue.enqueue({ ...request, name: "\0ff" }, binding);
  const first = await until(() => calls[0]);
  assert.deepEqual([...first.name], [255]);
  assert.deepEqual([...first.targetName], [255]);
  first.finish({ kind: "exists" });
  await until(() => row(queue).result);
  queue.propose(row(queue).conflict, "\\xFF");
  const { conflict } = row(queue);
  assert.equal(conflict.targetLabel, "\\xFF ⟨/FF⟩");
  assert.deepEqual(conflict.proposal, { key: "\\xFF", label: "\\xFF" });
  queue.keepBoth(conflict);
  const second = await until(() => calls[1]);
  assert.deepEqual([...second.name], [255]);
  assert.equal(second.targetName.toString(), "\\xFF");
  await until(() => seen.has("finalizing"));
  assert.ok(seen.has("copying"));
  queue.cancel(row(queue));
  assert.equal(second.control.stopped, true);
  second.finish(copied);
  assert.deepEqual(await until(() => row(queue).result), copied);
  assert.deepEqual(changed, [["Archive", undefined, "Archive", "\\xFF"]]);
});

for (const change of ["renamed", "replaced", "unreadable"]) {
  test("a published copy stays complete and visible when its folder is " + change, async t => {
    const { queue, binding, calls, pins, from, to } = await controlled(t);
    queue.enqueue(request, binding);
    const call = await until(() => calls[0]);
    await writeFile(join(to, "note"), "text", { flag: "wx" });
    if (change === "unreadable") {
      t.mock.method(pins[1], "stat", async () => { throw new Error("lost access"); });
    } else {
      await rename(to, to + "-old");
      if (change === "replaced") {
        await mkdir(to);
        await writeFile(join(to, "note"), "other");
      }
    }

    // Stop came too late, even when the disk shared all the data.
    queue.cancel(row(queue));
    const answer = change === "renamed" ? { kind: "copied", completedBytes: 0, isShared: true, notKept: [] } : copied;
    call.finish(answer);
    const result = await until(() => row(queue).result);
    assert.equal(row(queue).phase, "completed");
    assert.equal(row(queue).completedBytes, answer.completedBytes);
    assert.equal(queue.windowReason(new Set()), "result");
    assert.equal(queue.windowReason(new Set([row(queue).id])), undefined);
    assert.deepEqual(result, { ...answer, isFolderUnverified: true });
    queue.retry(row(queue));
    assert.equal(row(queue).attempt, 1);
    assert.equal(calls.length, 1);
    assert.equal(await readFile(join(from, "note"), "utf8"), "text");
    if (change === "replaced") assert.equal(await readFile(join(to, "note"), "utf8"), "other");
    queue.dismiss(row(queue));
    assert.equal(queue.windowReason(new Set()), undefined);
  });
}

test("a refresh error does not turn a completed copy into a failure", async t => {
  const { queue, binding, calls, changed } = await controlled(t);
  Object.freeze(changed);
  queue.enqueue(request, binding);
  const call = await until(() => calls[0]);
  const shared = { kind: "copied", completedBytes: 0, isShared: true, notKept: [] };
  call.finish(shared);
  assert.deepEqual(await until(() => row(queue).result), shared);
  queue.retry(row(queue));
  assert.equal(row(queue).attempt, 1);
});

test("committed copies and moves release both slots while the folder reads are pending", async t => {
  const reads = Promise.withResolvers();
  const { queue, binding, calls, changed } = await controlled(t, () => reads.promise);
  queue.enqueue(request, binding);
  queue.enqueue(move, binding);
  queue.enqueue(request, binding);
  await until(() => calls.length === 2);
  assert.ok(row(queue, 2).isQueued);
  const [copying, moving] = queue.snapshot().transfers;
  calls.find(call => call.control).finish(copied);
  await until(() => changed.length === 1);
  calls.find(call => !call.control).finish({ kind: "moved" });
  await until(() => changed.length === 2);
  assert.deepEqual(changed, [
    ["Archive", undefined, "Archive", "note"],
    ["Work", "note", "Archive", "note"],
  ]);

  // The published results must be visible independently of the readers.
  queue.cancel(copying);
  queue.cancel(moving);
  try {
    await until(() => calls[2] && row(queue).result && row(queue, 1).result);
    calls[2].finish(canceled);
    await until(() => row(queue, 2).result);
  } finally {
    reads.reject(new Error("listing unavailable"));
  }
  await delay(0);
  assert.deepEqual(row(queue).result, copied);
  assert.deepEqual(row(queue, 1).result, { kind: "moved", destinationStatus: "confirmed" });
  assert.deepEqual(row(queue, 2).result, canceled);
  queue.retry(row(queue));
  queue.retry(row(queue, 1));
  assert.equal(calls.length, 3);
});

test("a cross-volume refusal never falls back to copying", async t => {
  const { queue, binding, calls, changed, from, to } = await controlled(t);
  queue.enqueue(move, binding);
  const call = await until(() => calls[0]);
  assert.equal(call.control, undefined);
  assert.deepEqual(Buffer.from(call.item), binding.item);
  call.finish({ kind: "otherVolume" });
  assert.deepEqual(await until(() => row(queue).result), { kind: "otherVolume" });
  assert.equal(calls.length, 1);
  assert.deepEqual(changed, []);
  assert.equal(await readFile(join(from, "note"), "utf8"), "text");
  await assert.rejects(readFile(join(to, "note")), { code: "ENOENT" });
});

for (const [after, destinationStatus] of [
  ["same", "confirmed"], ["different", "changed"], ["missing", "changed"],
  ["unavailable", "unverified"], ["failed", "unverified"], ["rejected", "unverified"],
]) {
  test("rename committed and destination check was " + after, async t => {
    const { queue, binding, calls, changed, host } = await controlled(t);
    const identify = host.identifyEntries;
    let checked;
    host.identifyEntries = async (fd, bytes) => {
      if (!bytes.length) return identify(fd);
      checked = { fd, bytes };
      if (after === "rejected") throw new Error("post-check unavailable");
      const result = identify(fd, bytes);
      if (after === "different") result.identities[result.identities.length - 1] ^= 1;
      if (after === "missing") result.kinds[1] = 1;
      if (after === "unavailable") result.kinds[1] = 3;
      if (after === "failed") {
        result.kinds[1] = 5;
        result.values[1] = 5;
      }
      return result;
    };
    queue.enqueue({ ...move, name: "\0ff" }, binding);
    (await until(() => calls[0])).finish({ kind: "exists" });
    await until(() => row(queue).result);
    queue.propose(row(queue).conflict, "\\xFF");
    queue.keepBoth(row(queue).conflict);
    const call = await until(() => calls[1]);
    assert.equal(call.control, undefined);
    assert.deepEqual(Buffer.from(call.item), binding.item);
    assert.deepEqual([...call.name], [255]);
    assert.equal(call.targetName.toString(), "\\xFF");
    assert.equal(row(queue).phase, "renaming");
    queue.cancel(row(queue));
    call.finish({ kind: "moved" });
    assert.deepEqual(await until(() => row(queue).result), { kind: "moved", destinationStatus });
    assert.deepEqual(checked, { fd: call.target, bytes: call.targetName });
    assert.deepEqual(changed, [["Work", "\0ff", "Archive", "\\xFF"]]);
    queue.cancel(row(queue));
    queue.retry(row(queue));
    assert.equal(calls.length, 2);
    assert.equal(row(queue).phase, "completed");
    assert.equal(row(queue).completedBytes, 0);
    assert.equal(row(queue).fraction, undefined);
    assert.equal(queue.snapshot().bytesPerSecond, undefined);
  });
}

for (const change of ["renamed", "replaced", "unreadable", "unrelated"]) {
  test("Move rechecks the chosen location after the item (" + change + ")", async t => {
    const { queue, binding, calls, changed, host, pins, from, to } = await controlled(t);
    const identify = host.identifyEntries;
    host.identifyEntries = async (fd, bytes) => {
      const answer = identify(fd, bytes);
      if (bytes.length) {
        if (change === "unreadable") {
          t.mock.method(pins[1], "stat", async () => { throw new Error("lost access"); });
        } else if (change === "unrelated") {
          await writeFile(join(to, "sibling"), "other");
        } else {
          await rename(to, to + "-old");
          if (change === "replaced") {
            await mkdir(to);
            await writeFile(join(to, "note"), "different");
          }
        }
      }
      return answer;
    };
    queue.enqueue(move, binding);
    const call = await until(() => calls[0]);
    await rename(join(from, "note"), join(to, "note"));
    call.finish({ kind: "moved" });
    const isHere = change === "unrelated";
    const result = await until(() => row(queue).result);
    assert.deepEqual(result, { kind: "moved", destinationStatus: isHere ? "confirmed" : "unverified" });
    assert.equal(queue.windowReason(new Set()), isHere ? undefined : "result");
    assert.deepEqual(changed, [["Work", "note", "Archive", "note"]]);
    queue.retry(row(queue));
    assert.equal(calls.length, 1);
    assert.equal(row(queue).phase, "completed");
    if (isHere) {
      await rename(to, to + "-old");
      assert.equal(row(queue).result, result);
    }
    if (change === "replaced") assert.equal(await readFile(join(to, "note"), "utf8"), "different");
    assert.equal(await readFile(join(change === "unreadable" ? to : to + "-old", "note"), "utf8"), "text");
  });
}

const linux = process.platform === "linux" ? {} : { skip: "needs Linux directory pins" };

test("closing the cache stops new pins but keeps a late success", linux, async t => {
  const { home, binding, calls, host } = await controlled(t);
  let checks = 0;
  const identify = host.identifyEntries;
  host.identifyEntries = fd => { checks++; return identify(fd); };
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  await cache.preload(request.destination);
  const queue = cache.transfers;
  for (let i = 0; i < 3; i++) queue.enqueue(request, binding);
  await until(() => calls[1]);
  assert.ok(row(queue, 2).isQueued);
  cache.close();
  calls[0].finish(copied);
  calls[1].finish(canceled);
  await until(() => queue.snapshot().transfers.every(entry => entry.result));
  assert.equal(checks, 4);
  assert.equal(calls.length, 2);
  assert.deepEqual(row(queue, 2).result, { kind: "failed", side: "from", code: "ESTALE" });
  assert.deepEqual(queue.snapshot().transfers.slice(0, 2).map(entry => entry.result.kind).sort(), ["canceled", "copied"]);
  assert.equal(cache.get(request.destination), undefined);
});

async function displayed(cache, key) {
  await Promise.all([cache.preload(request.source), cache.preload(request.destination)]);
  const listing = cache.get(request.source);
  const entry = folderRows(listing, "ascending", "").byName.get(key);
  assert.ok(entry);
  return {
    source: { path: request.source, listing, entry },
    target: { path: request.destination, listing: cache.get(request.destination) },
  };
}

for (const operation of ["copy", "move"]) {
  test("a displayed byte name starts one " + operation + " with the original item", linux, async t => {
    const { home, from, binding, calls, host } = await controlled(t);
    await link(join(from, request.name), Buffer.concat([Buffer.from(from + "/"), Buffer.of(255)]));
    await writeFile(join(from, "\\xFF"), "literal");
    const cache = new FolderCache(home);
    t.after(() => cache.close());
    const { source, target } = await displayed(cache, "\0ff");
    const names = [];
    const identify = host.identifyEntries;
    host.identifyEntries = (fd, bytes) => {
      if (bytes.length) names.push([...bytes]);
      return identify(fd, bytes);
    };
    const lifetime = new AbortController();
    const result = await cache.startTransfer(operation, source, target, lifetime.signal);
    lifetime.abort();
    assert.deepEqual(result, { kind: "queued", id: row(cache.transfers).id });
    const call = await until(() => calls[0]);
    assert.deepEqual(names, [[255]]);
    assert.deepEqual([...call.name], [255]);
    assert.deepEqual([...call.targetName], [255]);
    assert.deepEqual(Buffer.from(call.item), binding.item);
    assert.equal(Boolean(call.control), operation === "copy");
    call.finish({ kind: "exists" });
    await until(() => row(cache.transfers).result);
    assert.equal(calls.length, 1);
    assert.equal(cache.transfers.snapshot().transfers.length, 1);
  });
}

test("a stale listing or a row outside the displayed snapshot never starts a job", linux, async t => {
  const { home, calls, host } = await controlled(t);
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  const { source, target } = await displayed(cache, request.name);
  const { signal } = new AbortController();
  const stale = { kind: "staleListing" };
  host.identifyEntries = assert.fail;
  assert.deepEqual(await cache.startTransfer("copy", { ...source, entry: { ...source.entry } }, target, signal), stale);
  assert.deepEqual(await cache.startTransfer("move", { ...source, listing: target.listing }, target, signal), stale);
  assert.deepEqual(await cache.startTransfer("copy", source, { ...target, listing: source.listing }, signal), stale);
  assert.deepEqual(cache.transfers.snapshot().transfers, []);
  assert.deepEqual(calls, []);
});

for (const change of ["item", "source", "destination", "selection", "closed", "quit state"]) {
  test("a change of " + change + " during identity capture starts no job", linux, async t => {
    const { home, from, to, calls, host } = await controlled(t);
    const cache = new FolderCache(home);
    t.after(() => cache.close());
    const { source, target } = await displayed(cache, request.name);
    const lifetime = new AbortController();
    const gate = Promise.withResolvers();
    const identify = host.identifyEntries;
    let reads = 0;
    host.identifyEntries = async (fd, bytes) => {
      const answer = identify(fd, bytes);
      reads++;
      await gate.promise;
      return answer;
    };
    const pending = cache.startTransfer("move", source, target, lifetime.signal);
    await until(() => reads === 2);
    if (change === "selection") lifetime.abort();
    else if (change === "closed") cache.close();
    else if (change === "quit state") cache.transfers.end();
    else if (change === "item") {
      await writeFile(join(home, "new"), "replacement");
      await rename(join(home, "new"), join(from, request.name));
    } else {
      const path = change === "source" ? from : to;
      await rename(path, path + "-old");
      await mkdir(path);
    }
    gate.resolve();
    const isCanceled = change === "selection" || change === "quit state";
    assert.deepEqual(await pending, { kind: isCanceled ? "canceled" : "staleListing" });
    assert.deepEqual(cache.transfers.snapshot().transfers, []);
    assert.deepEqual(calls, []);
  });
}

test("an unavailable identity, missing item or failed read cannot start a job", linux, async t => {
  const { home, calls, host } = await controlled(t);
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  const { source, target } = await displayed(cache, request.name);
  const identify = host.identifyEntries;
  const { signal } = new AbortController();
  for (const [proof, kind, expected] of [
    ["source", 3, "unsupported"], ["destination", 3, "unsupported"], ["item", 4, "unsupported"],
    ["item", 1, "staleListing"], ["item", 5, "failed"],
  ]) {
    host.identifyEntries = (fd, bytes) => {
      const answer = identify(fd, bytes);
      if ((proof === "destination") === !bytes.length) {
        const index = proof === "item" ? 1 : 0;
        answer.kinds[index] = kind;
        answer.values[index] = 5;
      }
      return answer;
    };
    assert.equal((await cache.startTransfer("copy", source, target, signal)).kind, expected);
  }
  assert.deepEqual(cache.transfers.snapshot().transfers, []);
  assert.deepEqual(calls, []);
});

function startSelection(cache, operation, source, entries, target, signal) {
  const selection = { path: source.path, listing: source.listing, entries };
  return operation === "copy"
    ? cache.startCopies(selection, target, signal)
    : cache.startMoves(selection, target, signal);
}

function identifySelection(host, path) {
  const identify = host.identifyEntries;
  host.itemAt = name => Buffer.from(String(statSync(path(name)).ino));
  host.identifyEntries = (fd, bytes, lengths) => {
    if (!bytes.length) return identify(fd);
    let offset = 0;
    const items = Array.from(lengths, length => host.itemAt(bytes.subarray(offset, offset += length)));
    const ids = [Buffer.from(String(fstatSync(fd).ino)), ...items];
    return { kinds: ids.map(() => 0), values: ids.map(id => id.length), identities: Buffer.concat(ids) };
  };
}

async function transferSelection(t, operation) {
  const { home, from, to, host, calls } = await controlled(t);
  const path = name => Buffer.concat([Buffer.from(from + "/"), name]);
  await writeFile(path(Buffer.of(255)), "byte");
  await writeFile(join(from, "\\xFF"), "literal");
  await writeFile(join(from, "last"), "last");
  await mkdir(join(from, "folder"));
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  const { source, target } = await displayed(cache, request.name);
  const { byName } = folderRows(source.listing, "ascending", "");
  const entries = ["\0ff", "\\xFF", request.name, "last"].map(name => byName.get(name));
  identifySelection(host, path);
  const lifetime = new AbortController();
  const start = (selected = entries) => startSelection(cache, operation, source, selected, target, lifetime.signal);
  return { start, entries, byName, host, calls, from, to, lifetime, cache, source, target, queue: cache.transfers };
}

test("large batches check every original row and parent before publishing an ordered selection", linux, async t => {
  const { home, from, host, calls, binding } = await controlled(t);
  for (let i = 0; i < 4200; i++) writeFileSync(join(from, String(i)), "");
  identifySelection(host, name => Buffer.concat([Buffer.from(from + "/"), name]));
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  await Promise.all([cache.preload(request.source), cache.preload(request.destination)]);
  const source = { path: request.source, listing: cache.get(request.source) };
  const target = { path: request.destination, listing: cache.get(request.destination),
    chosenIdentity: Buffer.from(binding.destinationParent) };
  const entries = source.listing.entries.slice().reverse();
  const queue = cache.transfers;
  const sizes = [];
  queue.subscribe(() => sizes.push(queue.snapshot().transfers.length));
  const start = (rows, signal = new AbortController().signal) =>
    startSelection(cache, "copy", source, rows, target, signal);

  // A cold lookup must yield before touching the entries at the end.
  const outside = [...entries.slice(0, -1), { ...entries.at(-1) }];
  const lifetime = new AbortController();
  const pending = start(outside, lifetime.signal);
  lifetime.abort();
  assert.deepEqual(await pending, canceled);
  assert.deepEqual(await start(outside), { kind: "staleListing" });
  folderRows(source.listing, "ascending", "");
  assert.deepEqual(await start(outside), { kind: "staleListing" });

  const identify = host.identifyEntries;
  let batches = 0;
  let replace = true;
  host.identifyEntries = (fd, bytes, lengths) => {
    const answer = identify(fd, bytes, lengths);
    if (bytes.length && ++batches === 2 && replace) answer.identities[0] ^= 1;
    return answer;
  };
  assert.deepEqual(await start(entries), { kind: "staleListing" });
  assert.deepEqual(sizes, []);
  assert.deepEqual(calls, []);

  batches = 0;
  replace = false;
  const selected = entries.slice();
  const ready = start(selected);
  selected.reverse();
  target.chosenIdentity.fill(0);
  const result = await ready;
  assert.ok(batches > 1);
  const rows = queue.snapshot().transfers;
  assert.deepEqual(result, { kind: "queued", ids: rows.map(job => job.id) });
  assert.deepEqual(rows.map(job => job.name), entries.map(entry => entry.name));
  assert.ok(sizes.length > 0 && sizes.every(size => size === entries.length));
  await until(() => calls.length === 2);
  queue.end();
  calls.forEach(call => call.finish(canceled));
  await until(() => queue.snapshot().transfers.every(job => job.result));
  assert.equal(calls.length, 2);
});

test("a delayed selection admits every job before a fast copy changes the listing", linux, async t => {
  const { start, entries, host, calls, to, queue, lifetime } = await transferSelection(t, "copy");
  const gate = Promise.withResolvers();
  const identify = host.identifyEntries;
  const lookups = [];
  host.identifyEntries = async (fd, bytes, lengths) => {
    lookups.push([...lengths]);
    const answer = identify(fd, bytes, lengths);
    if (bytes.length) await gate.promise;
    return answer;
  };
  const selected = [...entries];
  const ready = start(selected);
  await until(() => lookups.length === 2);
  assert.deepEqual(lookups, [[1, 4, 4, 4], []]);
  assert.deepEqual(queue.snapshot().transfers, []);
  assert.equal(calls.length, 0);
  selected.reverse();
  gate.resolve();
  const result = await ready;
  lifetime.abort();
  const jobs = queue.snapshot().transfers;
  assert.deepEqual(result, { kind: "queued", ids: jobs.map(job => job.id) });
  assert.deepEqual(jobs.map(job => job.name), entries.map(entry => entry.name));
  assert.deepEqual(jobs.map(job => job.isQueued), [false, false, true, true]);
  await until(() => calls.length === 2);
  const byte = calls.find(call => call.name.equals(Buffer.of(255)));
  const literal = calls.find(call => call.name.equals(Buffer.from("\\xFF")));
  assert.ok(byte && literal);
  assert.deepEqual(byte.targetName, byte.name);
  assert.deepEqual(literal.targetName, literal.name);
  assert.notDeepEqual(byte.item, literal.item);
  await writeFile(Buffer.concat([Buffer.from(to + "/"), byte.name]), "byte", { flag: "wx" });
  queue.cancel(jobs[3]);
  byte.finish(copied);
  literal.finish({ kind: "exists" });
  (await until(() => calls[2])).finish(copied);
  await until(() => queue.snapshot().transfers.every(job => job.result));
  assert.deepEqual(queue.snapshot().transfers.map(job => job.result.kind), ["copied", "exists", "copied", "canceled"]);
  assert.equal(calls.length, 3);
  assert.deepEqual(lookups.slice(2), [[], [], [], [], [], []]);
});

for (const operation of ["copy", "move"]) {
  test("a fresh listing of a replacement destination cannot admit a chosen " + operation, linux, async t => {
    const { cache, source, entries, to, target, lifetime, calls, queue } = await transferSelection(t, operation);
    const chosenIdentity = Buffer.from(String(statSync(to).ino));
    await rename(to, to + "-old");
    await mkdir(to);
    await cache.prepareForOpen(target.path);
    const replacement = { path: target.path, listing: cache.get(target.path), chosenIdentity };
    assert.ok(replacement.listing && !replacement.listing.error);
    assert.notEqual(String(statSync(to).ino), chosenIdentity.toString());
    assert.deepEqual(await startSelection(cache, operation, source, entries, replacement, lifetime.signal),
      { kind: "staleListing" });
    assert.deepEqual(queue.snapshot().transfers, []);
    assert.deepEqual(calls, []);
  });

  test("an empty, repeated, invalid or unlisted row never submits part of a " + operation, linux, async t => {
    const { start, entries, host, queue, byName } = await transferSelection(t, operation);
    host.identifyEntries = assert.fail;
    assert.deepEqual(await start([]), { kind: "failed", code: "EINVAL" });
    assert.deepEqual(await start([...entries, entries[0]]), { kind: "failed", code: "EINVAL" });
    assert.deepEqual(await start([byName.get("folder")]), { kind: "unsupported" });
    assert.deepEqual(await start([...entries, byName.get("folder")]), { kind: "unsupported" });
    assert.deepEqual(await start([...entries, { ...entries[0] }]), { kind: "staleListing" });
    assert.deepEqual(queue.snapshot().transfers, []);
  });

  test("a last item without proof refuses the entire " + operation + " selection", linux, async t => {
    const { start, queue, host } = await transferSelection(t, operation);
    const identify = host.identifyEntries;
    for (const [value, kind] of [[1, "staleListing"], [3, "unsupported"], [5, "failed"]]) {
      host.identifyEntries = (fd, bytes, lengths) => {
        const answer = identify(fd, bytes, lengths);
        if (bytes.length) {
          answer.kinds[lengths.length] = value;
          answer.values[lengths.length] = 5;
        }
        return answer;
      };
      assert.equal((await start()).kind, kind);
      assert.deepEqual(queue.snapshot().transfers, []);
    }
  });
}

test("a single move still accepts a folder", linux, async t => {
  const { cache, source, target, byName, lifetime, calls, queue } = await transferSelection(t, "move");
  const folder = { ...source, entry: byName.get("folder") };
  const result = await cache.startTransfer("move", folder, target, lifetime.signal);
  assert.deepEqual(result, { kind: "queued", id: row(queue).id });
  const call = await until(() => calls[0]);
  assert.equal(call.name.toString(), "folder");
  call.finish({ kind: "exists" });
  assert.equal((await until(() => row(queue).result)).kind, "exists");
});

for (const change of ["destination write", "replacement", "cancel", "quit"]) {
  test("a delayed selection and " + change + " start no copies", linux, async t => {
    const { start, from, to, lifetime, queue, host, calls } = await transferSelection(t, "copy");
    const gate = Promise.withResolvers();
    const identify = host.identifyEntries;
    let reads = 0;
    host.identifyEntries = async (...args) => {
      const answer = identify(...args);
      reads++;
      await gate.promise;
      return answer;
    };
    const ready = start();
    await until(() => reads === 2);
    if (change === "destination write") {
      await writeFile(join(to, "unrelated"), "other");
    } else if (change === "replacement") {
      await rename(join(from, "last"), join(from, "old"));
      await writeFile(join(from, "last"), "new");
    } else if (change === "cancel") {
      lifetime.abort();
    } else {
      queue.end();
    }
    gate.resolve();
    const isCanceled = change === "quit" || change === "cancel";
    assert.deepEqual(await ready, { kind: isCanceled ? "canceled" : "staleListing" });
    assert.deepEqual(queue.snapshot().transfers, []);
    assert.equal(calls.length, 0);
  });
}

test("a waiting copy keeps its own original name and identity", linux, async t => {
  const { start, queue, from, calls } = await transferSelection(t, "copy");
  assert.equal((await start()).kind, "queued");
  await until(() => calls.length === 2);
  await rename(join(from, "last"), join(from, "old"));
  await writeFile(join(from, "last"), "new");
  calls[0].finish(copied);
  calls[1].finish(copied);
  await until(() => calls.length === 4);
  calls.find(call => call.name.toString() === request.name).finish(copied);
  await until(() => queue.snapshot().transfers.every(job => job.result));
  assert.deepEqual(queue.snapshot().transfers.map(job => job.result.kind), ["copied", "copied", "copied", "otherItem"]);
});

for (const stop of ["cancel", "quit"]) {
  test("a committed rename survives " + stop + " independently of the other moves", linux, async t => {
    const { start, calls, queue, entries, host } = await transferSelection(t, "move");
    const identify = host.identifyEntries;
    const gate = Promise.withResolvers();
    const lookups = [];
    host.identifyEntries = async (fd, bytes, lengths) => {
      const result = identify(fd, bytes, lengths);
      lookups.push([...lengths]);
      if (lengths.length > 1) await gate.promise;
      // Another writer replaces the byte name at the destination before confirmation.
      if (lengths.length === 1) result.identities[result.identities.length - 1] ^= 1;
      return result;
    };
    const pending = start();
    await until(() => lookups.length === 2);
    assert.deepEqual(lookups, [[1, 4, 4, 4], []]);
    assert.deepEqual(queue.snapshot().transfers, []);
    gate.resolve();
    const result = await pending;
    const jobs = queue.snapshot().transfers;
    assert.deepEqual(result, { kind: "queued", ids: jobs.map(job => job.id) });
    assert.deepEqual(jobs.map(job => job.name), entries.map(entry => entry.name));
    assert.deepEqual(jobs.map(job => job.isQueued), [false, false, true, true]);
    await until(() => calls.length === 2);
    const byte = calls.find(call => call.name.equals(Buffer.of(255)));
    const literal = calls.find(call => call.name.equals(Buffer.from("\\xFF")));
    assert.ok(byte && literal);
    if (stop === "quit") queue.end();
    else {
      queue.cancel(jobs[0]);
      queue.cancel(jobs[3]);
    }
    byte.finish({ kind: "moved" });
    literal.finish({ kind: "exists" });
    if (stop === "cancel") (await until(() => calls[2])).finish({ kind: "otherVolume" });
    await until(() => queue.snapshot().transfers.every(job => job.result));
    const moved = { kind: "moved", destinationStatus: "changed" };
    assert.deepEqual(queue.snapshot().transfers.map(job => job.result), stop === "quit"
      ? [moved, canceled, canceled, canceled]
      : [moved, { kind: "exists" }, { kind: "otherVolume" }, canceled]);
    assert.equal(calls.length, stop === "quit" ? 2 : 3);
    assert.ok(calls.every(call => !call.control));
  });
}

for (const swap of ["from", "to", "item"]) {
  test("a waiting move checks its original " + swap + " identity", linux, async t => {
    const { start, from, to, calls, queue } = await transferSelection(t, "move");
    assert.equal((await start()).kind, "queued");
    await until(() => calls.length === 2);
    const path = swap === "item" ? join(from, "last") : swap === "from" ? from : to;
    await rename(path, path + "-old");
    if (swap === "item") await writeFile(path, "new");
    else await mkdir(path);
    calls[0].finish({ kind: "exists" });
    calls[1].finish({ kind: "exists" });
    if (swap === "item") {
      await until(() => calls.length === 4);
      calls.find(call => call.name.toString() === request.name).finish({ kind: "exists" });
    }
    await until(() => queue.snapshot().transfers.every(job => job.result));
    if (swap === "item") {
      assert.deepEqual(row(queue, 3).result, { kind: "otherItem" });
    } else {
      assert.equal(calls.length, 2);
      const stale = { kind: "failed", side: swap, code: "ESTALE" };
      assert.deepEqual(queue.snapshot().transfers.slice(2).map(job => job.result), [stale, stale]);
    }
  });
}

let native = linux;
if (!linux.skip && !process.env.CI) {
  try {
    addonPath();
  } catch {
    native = { skip: "needs the Kit native module" };
  }
}

async function nativeBinding(t, from, to, name) {
  const source = await open(from, "r");
  let target;
  try {
    target = await open(to, "r");
    const [a, b] = await Promise.all([identifyEntries(source, [name]), identifyEntries(target, [])]);
    for (const proof of [a.directory, a.entries[0], b.directory]) {
      if (!process.env.CI && proof.kind === "unavailable") return t.skip("volume cannot prove identity: " + proof.reason);
      assert.equal(proof.kind, "identified");
    }
    return { sourceParent: a.directory.identity, item: a.entries[0].identity, destinationParent: b.directory.identity };
  } finally {
    await Promise.all([source.close(), target?.close()]);
  }
}

for (const operation of ["copy", "move"]) {
  test("Kit " + operation + " asks again when the literal spelling is taken, then uses the exact byte key", native, async t => {
    const { home, from, to } = await folders(t);
    await writeFile(join(to, request.name), "existing");
    const binding = await nativeBinding(t, from, to, Buffer.from(request.name));
    if (!binding) return;
    const cache = new FolderCache(home);
    t.after(() => cache.close());
    const queue = cache.transfers;
    queue.enqueue({ ...request, operation }, binding);
    const original = await until(() => row(queue).result);
    if (!process.env.CI && original.kind === "unsupported") return t.skip("volume cannot transfer without replacement");
    assert.equal(original.kind, "exists");

    const literal = "\\xFF";
    queue.propose(row(queue).conflict, literal);
    const first = row(queue).conflict;
    await writeFile(join(to, literal), "competitor", { flag: "wx" });
    queue.keepBoth(first);
    assert.equal((await until(() => row(queue).result)).kind, "exists");
    assert.equal(row(queue).attempt, 2);
    assert.equal(row(queue).targetName, literal);
    assert.equal(row(queue).conflict.proposal, undefined);
    queue.propose(row(queue).conflict, "\0ff");
    const next = row(queue).conflict;
    assert.equal(next.targetLabel, literal);
    assert.deepEqual(next.proposal, { key: "\0ff", label: "\\xFF ⟨/FF⟩" });
    queue.propose(first, "obsolete");
    queue.keepBoth(first);
    assert.equal(row(queue).conflict, next);
    queue.keepBoth(next);
    queue.keepBoth(next);
    const done = await until(() => row(queue).result);
    assert.equal(done.kind, operation === "move" ? "moved" : "copied");
    assert.equal(row(queue).attempt, 3);
    assert.equal(row(queue).name, request.name);
    assert.equal(row(queue).targetName, "\0ff");
    assert.equal(row(queue).conflict, undefined);
    const raw = Buffer.concat([Buffer.from(to + "/"), Buffer.of(255)]);
    assert.equal(await readFile(raw, "utf8"), "text");
    assert.equal(await readFile(join(to, literal), "utf8"), "competitor");
    assert.equal(await readFile(join(to, request.name), "utf8"), "existing");
    if (operation === "move") await assert.rejects(readFile(join(from, request.name)), { code: "ENOENT" });
    else assert.equal(await readFile(join(from, request.name), "utf8"), "text");
  });

  test("Kit " + operation + " selection with a byte name, its literal spelling and a conflict", native, async t => {
    const { home, from, to } = await folders(t);
    const raw = dir => Buffer.concat([Buffer.from(dir + "/"), Buffer.of(255)]);
    await writeFile(raw(from), "byte");
    await writeFile(join(from, "\\xFF"), "literal");
    await writeFile(join(to, request.name), "existing");
    if (!await nativeBinding(t, from, to, Buffer.of(255))) return;
    const original = statSync(raw(from), { bigint: true });
    const cache = new FolderCache(home);
    t.after(() => cache.close());
    const { source, target } = await displayed(cache, request.name);
    const { byName } = folderRows(source.listing, "ascending", "");
    const entries = ["\0ff", request.name, "\\xFF"].map(name => byName.get(name));
    const started = await startSelection(cache, operation, source, entries, target, new AbortController().signal);
    assert.equal(started.kind, "queued");
    const queue = cache.transfers;
    await until(() => queue.snapshot().transfers.every(job => job.result));
    const jobs = queue.snapshot().transfers;
    assert.deepEqual(jobs.map(job => job.id), started.ids);
    const kinds = jobs.map(job => job.result.kind);
    if (!process.env.CI && kinds.includes("unsupported")) return t.skip("volume cannot transfer without replacement");
    assert.equal(await readFile(join(from, request.name), "utf8"), "text");
    if (operation === "move") {
      const moved = { kind: "moved", destinationStatus: "confirmed" };
      assert.deepEqual(jobs.map(job => job.result), [moved, { kind: "exists" }, moved]);
      const renamed = statSync(raw(to), { bigint: true });
      assert.equal(renamed.dev, original.dev);
      assert.equal(renamed.ino, original.ino);
      await assert.rejects(readFile(raw(from)), { code: "ENOENT" });
      await assert.rejects(readFile(join(from, "\\xFF")), { code: "ENOENT" });
      await until(() => cache.get(request.source)?.entries.length === 1);
    } else {
      assert.deepEqual(kinds, ["copied", "exists", "copied"]);
    }
    assert.equal(await readFile(raw(to), "utf8"), "byte");
    assert.equal(await readFile(join(to, request.name), "utf8"), "existing");
    assert.equal(await readFile(join(to, "\\xFF"), "utf8"), "literal");
    await until(() => cache.get(request.destination)?.entries.length === 3);
  });
}

test("Kit copies a byte name once and refuses a replacement behind Keep Both", native, async t => {
  const { home, from, to } = await folders(t);
  const path = dir => Buffer.concat([Buffer.from(dir + "/"), Buffer.of(255)]);
  await writeFile(path(from), "first");
  await writeFile(join(from, "\\xFF"), "literal");
  const binding = await nativeBinding(t, from, to, Buffer.of(255));
  if (!binding) return;
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  const queue = cache.transfers;
  const copy = { ...request, name: "\0ff" };
  const { source, target } = await displayed(cache, copy.name);
  const started = await cache.startTransfer("copy", source, target, new AbortController().signal);
  assert.equal(started.kind, "queued");
  const result = await until(() => row(queue).result);
  if (!process.env.CI && result.kind === "unsupported") return t.skip("volume cannot copy without replacement");
  assert.equal(result.kind, "copied");
  assert.equal(await readFile(path(to), "utf8"), "first");
  await until(() => cache.get(copy.destination)?.entries.some(entry => entry.name === copy.name));
  queue.enqueue(copy, binding);
  assert.equal((await until(() => row(queue, 1).result)).kind, "exists");
  await rename(join(from, request.name), path(from));
  queue.propose(row(queue, 1).conflict, "other");
  queue.keepBoth(row(queue, 1).conflict);
  assert.deepEqual(await until(() => row(queue, 1).result), { kind: "otherItem" });
  assert.equal(await readFile(path(to), "utf8"), "first");
  assert.equal(await readFile(path(from), "utf8"), "text");
  assert.equal(await readFile(join(from, "\\xFF"), "utf8"), "literal");
  await assert.rejects(readFile(join(to, "other")), { code: "ENOENT" });
});

test("Kit moves a byte name on Keep Both and refuses a replaced selection", native, async t => {
  const { home, from, to } = await folders(t);
  const raw = dir => Buffer.concat([Buffer.from(dir + "/"), Buffer.of(255)]);
  await writeFile(raw(from), "selected");
  await writeFile(raw(to), "existing");
  await writeFile(join(from, "\\xFF"), "literal");
  const binding = await nativeBinding(t, from, to, Buffer.of(255));
  if (!binding) return;
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  const queue = cache.transfers;
  const { source, target } = await displayed(cache, "\0ff");
  const started = await cache.startTransfer("move", source, target, new AbortController().signal);
  assert.equal(started.kind, "queued");
  const conflict = await until(() => row(queue).result);
  if (!process.env.CI && conflict.kind === "unsupported") return t.skip("volume cannot move without replacement");
  assert.equal(conflict.kind, "exists");
  assert.equal(await readFile(raw(from), "utf8"), "selected");
  assert.equal(await readFile(raw(to), "utf8"), "existing");
  queue.propose(row(queue).conflict, "kept");
  queue.keepBoth(row(queue).conflict);
  assert.deepEqual(await until(() => row(queue).result), { kind: "moved", destinationStatus: "confirmed" });
  assert.equal(await readFile(join(to, "kept"), "utf8"), "selected");
  assert.equal(await readFile(raw(to), "utf8"), "existing");
  assert.equal(await readFile(join(from, "\\xFF"), "utf8"), "literal");
  await assert.rejects(readFile(raw(from)), { code: "ENOENT" });

  // Give the old name to another file while the original still exists.
  await rename(join(from, "note"), raw(from));
  queue.enqueue({ ...move, name: "\0ff" }, binding);
  assert.deepEqual(await until(() => row(queue, 1).result), { kind: "otherItem" });
  assert.equal(await readFile(raw(from), "utf8"), "text");
  assert.equal(await readFile(raw(to), "utf8"), "existing");
});
