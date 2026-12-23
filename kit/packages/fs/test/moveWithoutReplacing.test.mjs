// The move that never replaces, through the package and the native module (the operation's own
// checks are Rust's: crates/core/src/fs/moving.rs). Everything happens in fresh folders
// (folder.mjs), removed at the end. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { closeSync, linkSync, mkdirSync, openSync, readFileSync, readdirSync, renameSync, rmSync, rmdirSync, statSync, writeFileSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { identifyEntries, moveWithoutReplacing } from "../src/index.ts";
import { folder, hex } from "./folder.mjs";
import { needsNative } from "./native.mjs";

const { reason, skip } = needsNative("moveWithoutReplacing");

test("the native module has the operation", { skip }, () => assert.equal(reason, undefined));

/** Moves `from` of the folder `work` to `to` of the folder `archive`. */
const move = (work, from, archive, to) =>
  moveWithoutReplacing({ directory: work.handle, name: from }, { directory: archive.handle, name: to });

test("a file and a folder, by handles and by descriptors", { skip }, async (t) => {
  const [work, archive] = [await folder(t), await folder(t)];
  work.write("Notes.txt", "notes");
  mkdirSync(join(work.path, "old"));
  writeFileSync(join(work.path, "old", "inner"), "x");
  assert.deepEqual(await move(work, "Notes.txt", archive, "Notes.txt"), { kind: "moved" });
  assert.deepEqual(
    await moveWithoutReplacing({ directory: work.handle.fd, name: "old" }, { directory: archive.handle.fd, name: "é new" }),
    { kind: "moved" },
  );
  assert.deepEqual(work.names(), []);
  assert.deepEqual(archive.names(), hex("Notes.txt", "é new"));
  assert.equal(archive.read("Notes.txt"), "notes");
  assert.equal(readFileSync(join(archive.path, "é new", "inner"), "utf8"), "x");
});

test("an occupied name keeps both items", { skip }, async (t) => {
  const [work, archive] = [await folder(t), await folder(t)];
  work.write("Notes.txt", "mine");
  mkdirSync(join(work.path, "full"));
  writeFileSync(join(work.path, "full", "inner"), "x");
  archive.write("Notes.txt", "theirs");
  // An empty folder is what a plain rename of a folder replaces.
  mkdirSync(join(archive.path, "empty"));
  linkSync(join(work.path, "Notes.txt"), join(archive.path, "linked"));
  for (const from of ["Notes.txt", "full"]) {
    for (const to of ["Notes.txt", "empty", "linked"]) {
      assert.deepEqual(await move(work, from, archive, to), { kind: "exists" }, `${from} to ${to}`);
    }
  }
  assert.deepEqual(work.names(), hex("Notes.txt", "full"));
  assert.deepEqual(archive.names(), hex("Notes.txt", "empty", "linked"));
  assert.equal(work.read("Notes.txt"), "mine");
  assert.equal(archive.read("Notes.txt"), "theirs");
  assert.deepEqual(readdirSync(join(work.path, "full")), ["inner"]);
  assert.deepEqual(readdirSync(join(archive.path, "empty")), []);
});

test("a folder into itself or below", { skip }, async (t) => {
  const work = await folder(t);
  mkdirSync(join(work.path, "a", "b"), { recursive: true });
  for (const below of ["a", "a/b"]) {
    const fd = openSync(join(work.path, below), "r");
    const result = await moveWithoutReplacing({ directory: work.handle, name: "a" }, { directory: fd, name: "new" });
    closeSync(fd);
    assert.deepEqual(result, { kind: "intoItself" }, below);
  }
  assert.deepEqual(work.names(), hex("a"));
  assert.deepEqual(readdirSync(join(work.path, "a")), ["b"]);
  assert.deepEqual(readdirSync(join(work.path, "a", "b")), []);
});

test("a missing entry, and a destination that was removed", { skip }, async (t) => {
  const [work, archive] = [await folder(t), await folder(t)];
  work.write("a", "a");
  archive.write("taken", "t");
  assert.deepEqual(await move(work, "none", archive, "free"), { kind: "missing" });
  assert.deepEqual(await move(work, "none", archive, "taken"), { kind: "missing" });
  mkdirSync(join(archive.path, "removed"));
  const removed = openSync(join(archive.path, "removed"), "r");
  rmdirSync(join(archive.path, "removed"));
  const result = await moveWithoutReplacing({ directory: work.handle, name: "a" }, { directory: removed, name: "a" });
  closeSync(removed);
  assert.deepEqual(result, { kind: "failed", code: "ENOENT" });
  assert.equal(work.read("a"), "a");
  assert.deepEqual(archive.names(), hex("taken"));
});

// A Mac on the runner has no second volume to write to.
test("another volume is refused", { skip: skip || (process.platform !== "linux" && "no second volume here") }, async (t) => {
  const [work, memory] = [await folder(t), await folder(t, "/dev/shm")];
  assert.notEqual(statSync(work.path).dev, statSync(memory.path).dev, "one volume: nothing is checked");
  work.write("a", "a");
  mkdirSync(join(work.path, "folder"));
  assert.deepEqual(await move(work, "a", memory, "a"), { kind: "otherVolume" });
  assert.deepEqual(await move(work, "folder", memory, "folder"), { kind: "otherVolume" });
  assert.deepEqual(work.names(), hex("a", "folder"));
  assert.deepEqual(memory.names(), []);
});

test("names: refused where not one entry's, else passed as their bytes", { skip }, async (t) => {
  const [work, archive] = [await folder(t), await folder(t)];
  work.write("a", "a");
  // The last is half of a surrogate pair: no UTF-8 of its own.
  for (const bad of ["", ".", "..", "sub/a", "/a", "a/", "a\0b", new Uint8Array(0), Buffer.from("sub/a"), "a\ud800"]) {
    assert.deepEqual(await move(work, bad, archive, "z"), { kind: "invalidName", name: "from" }, JSON.stringify(bad));
    assert.deepEqual(await move(work, "a", archive, bad), { kind: "invalidName", name: "to" }, JSON.stringify(bad));
  }
  assert.deepEqual(work.names(), hex("a"));
  assert.deepEqual(archive.names(), []);
  if (process.platform !== "linux") {
    t.diagnostic("the names that are not text were not tried: the Mac's file systems take only UTF-8");
    return;
  }
  const raw = Buffer.from([0x63, 0xe9, 0x20, 0xff, 0xfe]);
  // A view into a larger buffer, as a name cut out of a listing is.
  const other = new Uint8Array([0x61, 0x80, 0x81, 0x62]).subarray(1, 3);
  work.write(raw, "r");
  assert.deepEqual(await move(work, raw, archive, other), { kind: "moved" });
  assert.deepEqual(archive.names(), hex(other));
  work.write(raw, "again");
  assert.deepEqual(await move(work, raw, archive, other), { kind: "exists" });
  assert.equal(archive.read(other), "r");
  assert.equal(work.read(raw), "again");
});

test("one folder given twice answers as the rename does", { skip }, async (t) => {
  const work = await folder(t);
  work.write("a", "a");
  linkSync(join(work.path, "a"), join(work.path, "linked"));
  assert.deepEqual(await move(work, "a", work, "a"), { kind: "exists" });
  assert.deepEqual(await move(work, "a", work, "linked"), { kind: "exists" });
  assert.deepEqual(await move(work, "a", work, "b"), { kind: "moved" });
  assert.deepEqual(work.names(), hex("b", "linked"));
});

test("only the item that is meant is moved", { skip }, async (t) => {
  const [work, archive] = [await folder(t), await folder(t)];
  const go = (item) => moveWithoutReplacing({ directory: work.handle, name: "a" }, { directory: archive.handle, name: "a" }, { item });
  const identity = async () => (await identifyEntries(work.handle, ["a"])).entries[0].identity;
  work.write("a", "seen");
  assert.deepEqual(await go(Buffer.from("any")), { kind: "otherItem" });
  const seen = await identity();
  if (!seen) {
    t.diagnostic("nothing proves an item in the temporary folder");
    return;
  }
  // A save that replaces the file.
  work.write("new", "saved since");
  renameSync(join(work.path, "new"), join(work.path, "a"));
  assert.deepEqual(await go(seen), { kind: "otherItem" });
  assert.equal(work.read("a"), "saved since");
  assert.deepEqual(archive.names(), []);
  assert.deepEqual(await go(await identity()), { kind: "moved" });
  assert.equal(archive.read("a"), "saved since");
});

test("a mistake in the caller's code rejects", { skip }, async (t) => {
  const work = await folder(t);
  const right = { directory: work.handle, name: "a" };
  await assert.rejects(moveWithoutReplacing(right, right, { item: "a" }), TypeError);
  for (const wrong of [undefined, "a", { name: "a" }, { directory: work.path, name: "a" }, { directory: work.handle, name: 1 }]) {
    await assert.rejects(moveWithoutReplacing(wrong, right), TypeError);
    await assert.rejects(moveWithoutReplacing(right, wrong), TypeError);
  }
});

// Node's thread pool has four threads: with more calls waiting than that, the descriptors are
// closed, and their numbers given to other folders, before most of them run.
test("directories closed right after the call are still the ones used", { skip }, async (t) => {
  const [work, archive, decoy] = [await folder(t), await folder(t), await folder(t)];
  const names = Array.from({ length: 100 }, (_, i) => `n${i}`);
  for (const n of names) {
    work.write(n, "right");
    decoy.write(n, "wrong");
  }
  const fds = [openSync(work.path, "r"), openSync(archive.path, "r")];
  const calls = names.map((n) => moveWithoutReplacing({ directory: fds[0], name: n }, { directory: fds[1], name: `${n}-new` }));
  fds.forEach((fd) => closeSync(fd));
  const reused = [openSync(decoy.path, "r"), openSync(decoy.path, "r")];
  assert.deepEqual([...reused].sort(), [...fds].sort(), "the numbers were not given again: nothing is checked");
  assert.deepEqual(new Set((await Promise.all(calls)).map((r) => r.kind)), new Set(["moved"]));
  reused.forEach((fd) => closeSync(fd));
  assert.deepEqual(work.names(), []);
  assert.deepEqual(archive.names(), hex(...names.map((n) => `${n}-new`)));
  assert.deepEqual(decoy.names(), hex(...names));
});

test("a name another writer creates meanwhile is never replaced", { skip }, async (t) => {
  const [work, archive] = [await folder(t), await folder(t)];
  const seen = { moved: 0, exists: 0 };
  for (let round = 0; round < 1000; round++) {
    work.write("Notes.txt", `mine ${round}`);
    const create = () => writeFile(join(archive.path, "Notes.txt"), `theirs ${round}`, { flag: "wx" }).then(() => true, (e) => {
      assert.equal(e.code, "EEXIST");
      return false;
    });
    // Both go to the thread pool, each first in every other round.
    const first = round % 2 ? create() : undefined;
    const call = move(work, "Notes.txt", archive, "Notes.txt");
    const [result, isCreated] = await Promise.all([call, first ?? create()]);
    seen[result.kind]++;
    if (isCreated) {
      assert.deepEqual([result.kind, work.read("Notes.txt"), archive.read("Notes.txt")], ["exists", `mine ${round}`, `theirs ${round}`]);
      rmSync(join(work.path, "Notes.txt"));
    } else {
      assert.deepEqual([result.kind, work.names(), archive.read("Notes.txt")], ["moved", [], `mine ${round}`]);
    }
    rmSync(join(archive.path, "Notes.txt"));
  }
  t.diagnostic(`1000 rounds: ${JSON.stringify(seen)}`);
  assert.ok(seen.moved > 0 && seen.exists > 0, JSON.stringify(seen));
});
