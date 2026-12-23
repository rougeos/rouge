import assert from "node:assert/strict";
import { fstatSync, statSync } from "node:fs";
import { mkdir, mkdtemp, open, readFile, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { identifyEntries } from "@rouge-kit/fs";
import { addonPath } from "@rouge-kit/react/addon";
import { copyProducer } from "../src/copyProducer.ts";
import { FolderCache } from "../src/folderCache.ts";
import { TransferQueue } from "../src/transferQueue.ts";

const request = { operation: "copy", source: "Work", destination: "Archive", name: "note" };
const copied = { kind: "copied", completedBytes: 4, isShared: false };
const canceled = { kind: "canceled" };
const row = (queue, index = 0) => queue.snapshot().transfers[index];

async function until(read) {
  for (let i = 0; i < 500; i++) {
    const value = read();
    if (value) return value;
    await delay(10);
  }
  assert.fail("Timed out waiting for a copy");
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
    identifyEntries(fd) {
      const identities = token(fstatSync(fd));
      return { kinds: Uint8Array.of(0), values: Uint32Array.of(identities.length), identities };
    },
    copyWithoutReplacing(source, name, item, target, targetName, control) {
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
  const queue = new TransferQueue(copyProducer(async path => {
    const handle = await open(join(home, path), "r");
    pins.push(handle);
    return handle;
  }, path => changed.push(path)));
  t.after(() => {
    globalThis.__kitHost = previous;
    for (const call of calls) call.finish(canceled);
    assert.ok(pins.every(handle => handle.fd === -1));
  });
  return { home, from, to, binding, queue, host, pins, changed, calls };
}

test("a replaced file cannot take the queued item's place", async t => {
  const { queue, binding, from, calls, changed } = await controlled(t);
  for (let i = 0; i < 3; i++) queue.enqueue(request, binding);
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
  test("Keep Both refuses a different " + swap, async t => {
    const { queue, binding, from, to, calls, changed } = await controlled(t);
    queue.enqueue(request, binding);
    (await until(() => calls[0])).finish({ kind: "exists", incoming: 4, existing: 2 });
    const conflict = await until(() => row(queue).result);
    assert.deepEqual(conflict.sizes, { incoming: 4, existing: 2 });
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

test("missing proof, a missing target and a move never attempt a copy", async t => {
  const { queue, binding, host, calls, to } = await controlled(t);
  host.identifyEntries = () => ({ kinds: [3], values: [0], identities: Buffer.alloc(0) });
  queue.enqueue(request, binding);
  assert.deepEqual(await until(() => row(queue).result), { kind: "unsupported" });
  await rename(to, to + "-old");
  queue.retry(row(queue));
  assert.deepEqual(await until(() => row(queue).result), { kind: "failed", code: "ENOENT", side: "to" });
  queue.enqueue({ ...request, operation: "move" }, binding);
  assert.deepEqual(await until(() => row(queue, 1).result), { kind: "unsupported" });
  assert.equal(calls.length, 0);
});

test("cancel while checking parents never starts the copy", async t => {
  const { queue, binding, host, calls, pins } = await controlled(t);
  const gate = Promise.withResolvers();
  const identify = host.identifyEntries;
  host.identifyEntries = async fd => { await gate.promise; return identify(fd); };
  queue.enqueue(request, binding);
  await until(() => pins.length === 2);
  queue.cancel(row(queue));
  gate.resolve();
  assert.deepEqual(await until(() => row(queue).result), canceled);
  assert.equal(calls.length, 0);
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
  assert.deepEqual(changed, ["Archive"]);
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

test("Kit copies a byte name once and refuses a replacement behind Keep Both", native, async t => {
  const { home, from, to } = await folders(t);
  const path = dir => Buffer.concat([Buffer.from(dir + "/"), Buffer.of(255)]);
  await writeFile(path(from), "first");
  await writeFile(join(from, "\\xFF"), "literal");
  const source = await open(from, "r");
  const target = await open(to, "r");
  const [a, b] = await Promise.all([identifyEntries(source, [Buffer.of(255)]), identifyEntries(target, [])])
    .finally(() => Promise.all([source.close(), target.close()]));
  for (const proof of [a.directory, a.entries[0], b.directory]) {
    if (!process.env.CI && proof.kind === "unavailable") return t.skip("volume cannot prove identity: " + proof.reason);
    assert.equal(proof.kind, "identified");
  }
  const binding = { sourceParent: a.directory.identity, item: a.entries[0].identity, destinationParent: b.directory.identity };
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
