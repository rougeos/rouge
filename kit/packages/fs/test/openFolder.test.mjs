// Opening a folder below an open one and using it, through the package and the native module (what
// is inside and what is not is checked in Rust: crates/core/src/fs/below.rs). Everything happens in a
// fresh folder, removed at the end. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, symlinkSync, watch, writeFileSync } from "node:fs";
import { lstat, readdir } from "node:fs/promises";
import { join } from "node:path";
import {
  copyWithoutReplacing, createFolder, holdEntries, identifyEntries, linkedFolders, moveToTrash,
  moveWithoutReplacing, openFolder, openRegularFile, putBack, readTrashRecord, releaseHeld,
  renameWithoutReplacing,
} from "../src/index.ts";
import { folder } from "./folder.mjs";
import { needsNative } from "./native.mjs";

const { reason, skip } = needsNative("openFolder");
const linux = skip || (process.platform !== "linux" && "Linux only");

async function opened(t, directory, path) {
  const answer = await openFolder(directory, path);
  assert.equal(answer.kind, "opened", JSON.stringify(answer));
  t.after(() => answer.folder.close());
  return answer.folder;
}

async function tree(t) {
  const d = await folder(t);
  mkdirSync(join(d.path, "a/b"), { recursive: true });
  d.write("a/file", "x");
  symlinkSync("..", join(d.path, "a/up"));
  return d;
}

test("the native module has the operation", { skip }, () => assert.equal(reason, undefined));

test("each answer is told apart", { skip }, async (t) => {
  const d = await tree(t);
  await opened(t, d.handle, "a/b");
  assert.deepEqual(await openFolder(d.handle, "none"), { kind: "missing" });
  assert.deepEqual(await openFolder(d.handle, "a/file"), { kind: "notFolder" });
  assert.deepEqual(await openFolder(d.handle, "a/../.."), { kind: "outside" });
  assert.deepEqual(await openFolder(d.handle, "/a"), { kind: "invalidName" });
  assert.deepEqual(await openFolder(d.handle, "\ud800"), { kind: "invalidName" });
  const aborted = AbortSignal.abort(new Error("gone"));
  await assert.rejects(openFolder(d.handle, "a", { signal: aborted }), /gone/);
});

test("the open folder is listed, looked into and watched without its path", { skip: linux }, async (t) => {
  const d = await tree(t);
  const a = await opened(t, d.handle, "a");
  const listed = await a.use(async (path) => ({
    names: (await readdir(path)).sort(), size: (await lstat(`${path}/file`)).size,
  }));
  assert.deepEqual(listed, { kind: "used", value: { names: ["b", "file", "up"], size: 1 } });
  let seen;
  const change = new Promise((resolve) => { seen = resolve; });
  const { value: watcher } = await a.use((path) => watch(path, (_, name) => seen(name)));
  t.after(() => watcher.close());
  writeFileSync(join(d.path, "a/new"), "");
  assert.equal(await change, "new");
});

test("close ends new uses at once and waits for the last one", { skip: linux }, async (t) => {
  const d = await tree(t);
  const a = await opened(t, d.handle, "a");
  const fd = a.fd;
  let end;
  let isAborted = false;
  let isEnded = false;
  const using = a.use((path, signal) => {
    signal.addEventListener("abort", () => { isAborted = true; });
    return new Promise((resolve) => {
      // Once: after the close, the path leads nowhere.
      end = () => {
        if (!isEnded) {
          isEnded = true;
          resolve(readdir(path));
        }
      };
    });
  });
  // A check that fails below ends the use too, rather than leave it to the time limit.
  t.after(() => end());
  let isClosed = false;
  const closing = a.close().then(() => { isClosed = true; });
  assert.equal(a.fd, -1);
  assert.equal(isAborted, true);
  assert.deepEqual(await a.use(() => assert.fail("run after close")), { kind: "retired" });
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(isClosed, false, "closed under a use");
  end();
  assert.equal((await using).value.length, 3, "the number led to the folder until the use ended");
  await closing;
  await assert.rejects(lstat(`/proc/self/fd/${fd}/file`), "closed after it");
});

test("close from a use's own signal is the same close", { skip: linux }, async (t) => {
  const d = await tree(t);
  const a = await opened(t, d.handle, "a");
  let end;
  let inner;
  const using = a.use((_, signal) => {
    signal.addEventListener("abort", () => { inner = a.close(); }, { once: true });
    return new Promise((resolve) => { end = resolve; });
  });
  t.after(() => end());
  const outer = a.close();
  assert.equal(inner, outer);
  end();
  await using;
  await outer;
});

test("every call answers a closed folder as closed", { skip: linux }, async (t) => {
  const d = await tree(t);
  const gone = await opened(t, d.handle, "a");
  await gone.close();
  const here = { directory: d.handle, name: "a" };
  const there = { directory: gone, name: "x" };
  const failed = { kind: "failed", code: "EBADF" };
  assert.deepEqual(await openFolder(gone, "b"), failed);
  assert.deepEqual(await createFolder(gone, "x"), failed);
  assert.deepEqual(await openRegularFile(gone, "file"), failed);
  assert.deepEqual(await renameWithoutReplacing(gone, "file", "x"), failed);
  assert.deepEqual(await moveWithoutReplacing(there, here), failed);
  assert.deepEqual(await moveWithoutReplacing(here, there), failed);
  assert.deepEqual(await copyWithoutReplacing(there, here), { ...failed, side: "from" });
  d.write("f", "x");
  assert.deepEqual(await copyWithoutReplacing({ directory: d.handle, name: "f" }, there), { ...failed, side: "to" });
  assert.deepEqual(await moveToTrash(there, d.handle, { path: "x", deletedAt: new Date() }), failed);
  assert.deepEqual(await putBack(gone, "x", there), failed);
  assert.deepEqual(await readTrashRecord(gone, "x"), failed);
  assert.deepEqual((await identifyEntries(gone, ["x"])).directory, failed);
  const held = await holdEntries(gone, ["x"]);
  t.after(held.release);
  assert.deepEqual(held.directory, failed);
  await assert.rejects(releaseHeld(gone), { code: "EBADF" });
  assert.deepEqual(await linkedFolders(gone, ["x"], { within: d.handle }), [{ kind: "unknown" }]);
});
