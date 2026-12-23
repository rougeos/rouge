import assert from "node:assert/strict";
import { fstatSync, statSync } from "node:fs";
import { mkdir, mkdtemp, open, readFile, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { identifyEntries } from "@rouge-kit/fs";
import { addonPath } from "@rouge-kit/react/addon";
import { transferProducer } from "../src/transferProducer.ts";
import { FolderCache } from "../src/folderCache.ts";
import { TransferQueue } from "../src/transferQueue.ts";

const request = { operation: "copy", source: "Work", destination: "Archive", name: "note" };
const move = { ...request, operation: "move" };
const copied = { kind: "copied", completedBytes: 4, isShared: false };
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
async function controlled(t) {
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
    dispatch(source, name, item, target, targetName, control) {
      const answer = Promise.withResolvers();
      calls.push({ source, name, item, target, targetName, control, finish: answer.resolve });
      if (Buffer.compare(item, token(statSync(join(from, request.name)))) !== 0) {
        answer.resolve({ kind: "otherItem" });
      }
      return answer.promise;
    },
  };
  const previous = globalThis.__kitHost;
  globalThis.__kitHost = host;
  const queue = new TransferQueue(transferProducer(async path => {
    const handle = await open(join(home, path), "r");
    pins.push(handle);
    return handle;
  }, async (...edit) => { changed.push(edit); }));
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
      queue.keepBoth(row(queue), "note copy");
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
  queue.keepBoth(row(queue), "\\xFF");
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

test("a refresh error does not turn a completed copy into a failure", async t => {
  const { queue, binding, calls, changed } = await controlled(t);
  Object.freeze(changed);
  queue.enqueue(request, binding);
  const call = await until(() => calls[0]);
  const shared = { kind: "copied", completedBytes: 0, isShared: true };
  call.finish(shared);
  assert.deepEqual(await until(() => row(queue).result), shared);
  queue.retry(row(queue));
  assert.equal(row(queue).attempt, 1);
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
    queue.keepBoth(row(queue), "\\xFF");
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
  await cache.preload(copy.destination);
  queue.enqueue(copy, binding);
  const result = await until(() => row(queue).result);
  if (!process.env.CI && result.kind === "unsupported") return t.skip("volume cannot copy without replacement");
  assert.equal(result.kind, "copied");
  assert.equal(await readFile(path(to), "utf8"), "first");
  await until(() => cache.get(copy.destination)?.entries.some(entry => entry.name === copy.name));
  queue.enqueue(copy, binding);
  assert.equal((await until(() => row(queue, 1).result)).kind, "exists");
  await rename(join(from, request.name), path(from));
  queue.keepBoth(row(queue, 1), "other");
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
  queue.enqueue({ ...move, name: "\0ff" }, binding);
  const conflict = await until(() => row(queue).result);
  if (!process.env.CI && conflict.kind === "unsupported") return t.skip("volume cannot move without replacement");
  assert.equal(conflict.kind, "exists");
  assert.equal(await readFile(raw(from), "utf8"), "selected");
  assert.equal(await readFile(raw(to), "utf8"), "existing");
  queue.keepBoth(row(queue), "kept");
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
