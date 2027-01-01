// A copy that never replaces, its count and its cancel, through the package and the native module
// (the operation's own checks are Rust's: crates/core/src/fs/copy.rs). In fresh folders under the
// system's temporary folder. A volume that shares data between files, as a Mac's, makes most copies
// at once: what is said of a count holds where one was given.
import { test } from "node:test";
import assert from "node:assert/strict";
import { closeSync, constants, mkdirSync, openSync, readSync, renameSync, statSync, symlinkSync, unlinkSync, utimesSync, writeFileSync } from "node:fs";
import { open, readFile, stat } from "node:fs/promises";
import { join } from "node:path";
import { copyAttributes, copyWithoutReplacing, identifyEntries, openRegularFile } from "../src/index.ts";
import { folder, hex, provingPlace } from "./folder.mjs";
import { needsNative } from "./native.mjs";

const { reason, skip } = needsNative("copyWithoutReplacing");
const open_ = needsNative("copyOpenFileWithoutReplacing");

const MIB = 1 << 20;
const content = (size) => Buffer.alloc(size, Buffer.from(Array.from({ length: 251 }, (_, i) => i)));

/** The folders Work and Archive of a person, made up. */
async function folders(t, place) {
  const work = await folder(t, place);
  const archive = await folder(t, place);
  const copy = (from, to, options) => copyWithoutReplacing({ directory: work.handle, name: from }, { directory: archive.handle, name: to }, options);
  return { work, archive, copy };
}

test("the native module has the operation", { skip }, () => assert.equal(reason, undefined));

test("a file is copied whole, with its permissions and time", { skip }, async (t) => {
  const { work, archive, copy } = await folders(t);
  const bytes = content(3 * MIB + 5);
  writeFileSync(join(work.path, "Film é.mov"), bytes, { mode: 0o640 });
  utimesSync(join(work.path, "Film é.mov"), 1_000_000_000, 1_000_000_000);
  const result = await copy("Film é.mov", Buffer.from("Film copy.mov"));
  t.diagnostic(JSON.stringify(result));
  assert.deepEqual(result, { kind: "copied", completedBytes: result.isShared ? 0 : bytes.length, isShared: result.isShared, notKept: [] });
  assert.ok(bytes.equals(await readFile(join(archive.path, "Film copy.mov"))));
  const facts = statSync(join(archive.path, "Film copy.mov"));
  assert.deepEqual([facts.mode & 0o777, facts.mtimeMs], [0o640, 1_000_000_000_000]);
  assert.deepEqual(archive.names(), hex("Film copy.mov"));
});

test("the count begins at zero, grows, and is whole before the end", { skip }, async (t) => {
  const { work, copy } = await folders(t);
  const size = 128 * MIB;
  writeFileSync(join(work.path, "a"), content(size));
  const seen = [];
  const result = await copy("a", "b", { onProgress: (p) => seen.push(p) });
  t.diagnostic(`${seen.length} readings, shared: ${result.isShared}`);
  if (result.isShared) {
    assert.deepEqual(seen, []);
    return;
  }
  assert.deepEqual(seen[0], { phase: "copying", completedBytes: 0, totalBytes: size });
  assert.deepEqual(seen.slice(-2), ["copying", "finalizing"].map((phase) => ({ phase, completedBytes: size, totalBytes: size })));
  assert.ok(seen.slice(0, -1).every((p, i) => p.phase === "copying" && (i === 0 || p.completedBytes > seen[i - 1].completedBytes)));
});

test("an empty file", { skip }, async (t) => {
  const { work, copy } = await folders(t);
  work.write("a", "");
  const seen = [];
  assert.deepEqual(await copy("a", "b", { onProgress: (p) => seen.push(p) }), { kind: "copied", completedBytes: 0, isShared: false, notKept: [] });
  assert.deepEqual(seen, ["copying", "finalizing"].map((phase) => ({ phase, completedBytes: 0, totalBytes: 0 })));
});

test("a refusal says why and leaves both sides as they were", { skip }, async (t) => {
  const { work, archive, copy } = await folders(t);
  work.write("a", "incoming");
  mkdirSync(join(work.path, "folder"));
  symlinkSync("a", join(work.path, "link"));
  archive.write("file", "old");
  mkdirSync(join(archive.path, "folder"));
  const none = { onProgress: () => assert.fail("nothing was copied") };
  assert.deepEqual(await copy("a", "file", none), { kind: "exists", sizes: { incoming: 8, existing: 3 } });
  assert.deepEqual(await copy("a", "folder", none), { kind: "exists" });
  assert.deepEqual(await copy("none", "b", none), { kind: "missing" });
  assert.deepEqual(await copy("folder", "b", none), { kind: "notRegular" });
  assert.deepEqual(await copy("link", "b", none), { kind: "notRegular" });
  for (const bad of ["", "..", "x/y", "a\0", "\ud800"]) {
    assert.deepEqual(await copy(bad, "b", none), { kind: "invalidName", name: "from" });
    assert.deepEqual(await copy("a", bad, none), { kind: "invalidName", name: "to" });
  }
  assert.equal(archive.read("file"), "old");
  assert.deepEqual(archive.names(), hex("file", "folder"));
  assert.equal(work.read("a"), "incoming");
});

test("only the file that is meant is copied", { skip }, async (t) => {
  const { work, archive, copy } = await folders(t, await provingPlace());
  work.write("a", "seen");
  const { entries: [seen] } = await identifyEntries(work.handle, ["a"]);
  assert.deepEqual(await copy("a", "b", { item: Buffer.from("any") }), { kind: "otherItem" });
  assert.equal((await copy("a", "b", { item: seen.identity })).kind, "copied");
  // A save that replaces the file.
  work.write("new", "saved since");
  renameSync(join(work.path, "new"), join(work.path, "a"));
  assert.deepEqual(await copy("a", "c", { item: seen.identity }), { kind: "otherItem" });
  assert.deepEqual(archive.names(), hex("b"));
  assert.equal(archive.read("b"), "seen");
});

test("a canceled copy leaves nothing, and one that was made is whole", { skip }, async (t) => {
  const { work, archive, copy } = await folders(t);
  const size = 64 * MIB;
  writeFileSync(join(work.path, "a"), content(size));
  assert.deepEqual(await copy("a", "before", { signal: AbortSignal.abort() }), { kind: "canceled" });
  const stop = new AbortController();
  const going = copy("a", "during", { signal: stop.signal });
  stop.abort();
  const during = await going;
  t.diagnostic(`canceled at once: ${during.kind}`);
  assert.ok(during.kind === "canceled" || during.isShared, JSON.stringify(during));
  const late = new AbortController();
  assert.equal((await copy("a", "after", { signal: late.signal })).kind, "copied");
  late.abort();
  assert.deepEqual(archive.names(), during.kind === "copied" ? hex("during", "after") : hex("after"));
  assert.equal((await stat(join(archive.path, "after"))).size, size);
});

test("many copies at once leave the app's other file work free", { skip }, async (t) => {
  const { work, archive, copy } = await folders(t);
  const size = 16 * MIB;
  writeFileSync(join(work.path, "a"), content(size));
  let isOver = false;
  const going = Promise.all(Array.from({ length: 8 }, (_, i) => copy("a", `copy ${i}`))).finally(() => (isOver = true));
  let [asked, longest] = [0, 0];
  while (!isOver) {
    const start = performance.now();
    await stat(work.path);
    longest = Math.max(longest, performance.now() - start);
    asked++;
  }
  assert.ok((await going).every((r) => r.kind === "copied"));
  t.diagnostic(`${asked} looks at a folder meanwhile, the longest ${longest.toFixed(1)} ms`);
  assert.equal(archive.names().length, 8);
  assert.ok(content(size).equals(await readFile(join(archive.path, "copy 7"))));
});

test("the directories may be closed at once, and closed ones are refused by side", { skip }, async (t) => {
  const { work, archive } = await folders(t);
  work.write("a", "a");
  const [from, to] = await Promise.all([open(work.path), open(archive.path)]);
  const going = copyWithoutReplacing({ directory: from, name: "a" }, { directory: to.fd, name: "b" });
  const closed = Promise.all([from.close(), to.close()]);
  assert.equal((await going).kind, "copied");
  await closed;
  const gone = { directory: 1_000_000, name: "c" };
  assert.deepEqual(await copyWithoutReplacing(gone, { directory: archive.handle, name: "c" }), { kind: "failed", code: "EBADF", side: "from" });
  assert.deepEqual(await copyWithoutReplacing({ directory: work.handle, name: "a" }, gone), { kind: "failed", code: "EBADF", side: "to" });
});

/** As `folders`, with `a` in Work opened as an app opens it, and a copy of that open file. */
async function opened(t, bytes, place) {
  const made = await folders(t, place);
  writeFileSync(join(made.work.path, "a"), bytes);
  const answer = await openRegularFile(made.work.handle, "a");
  assert.equal(answer.kind, "opened");
  const { file } = answer;
  t.after(() => file.close());
  const copyOpen = (to, options) => copyWithoutReplacing(file, { directory: made.archive.handle, name: to }, options);
  return { ...made, file, copyOpen };
}

test("what is open is copied, whatever has its name by then", { skip: open_.skip }, async (t) => {
  assert.equal(open_.reason, undefined);
  const bytes = content(3 * MIB + 5);
  for (const change of ["replaced", "removed"]) {
    const { work, archive, copyOpen } = await opened(t, bytes);
    if (change === "replaced") {
      work.write("new", "saved since");
      renameSync(join(work.path, "new"), join(work.path, "a"));
    } else {
      unlinkSync(join(work.path, "a"));
    }
    const result = await copyOpen("b");
    t.diagnostic(`name ${change}: ${JSON.stringify(result)}`);
    assert.deepEqual(result, { kind: "copied", completedBytes: result.isShared ? 0 : bytes.length, isShared: result.isShared, notKept: [] });
    assert.ok(bytes.equals(await readFile(join(archive.path, "b"))), change);
    assert.deepEqual(archive.names(), hex("b"));
  }
});

test("the caller reads on from its open file, before the copy and during it", { skip: open_.skip }, async (t) => {
  const bytes = content(16 * MIB);
  const { archive, file, copyOpen } = await opened(t, bytes);
  const read = () => {
    const part = Buffer.alloc(100);
    readSync(file.fd, part);
    return part;
  };
  assert.ok(read().equals(bytes.subarray(0, 100)));
  const going = Promise.all([copyOpen("b"), copyOpen("c")]);
  assert.ok(read().equals(bytes.subarray(100, 200)));
  assert.ok((await going).every((r) => r.kind === "copied"));
  assert.ok(read().equals(bytes.subarray(200, 300)));
  for (const name of ["b", "c"]) {
    assert.ok(bytes.equals(await readFile(join(archive.path, name))), name);
  }
});

test("the open file may be closed at once", { skip: open_.skip }, async (t) => {
  const { work, archive } = await folders(t);
  const bytes = content(3 * MIB);
  writeFileSync(join(work.path, "a"), bytes);
  work.write("other", "other");
  // The next file opened takes the number: this test's, or one of the copy's own, which another
  // thread opens. The copy is right either way; there are turns until the test's was first.
  let isTaken = false;
  for (let turn = 0; turn < 50 && !isTaken; turn++) {
    const name = `b${turn}`;
    const fd = openSync(join(work.path, "a"));
    const going = copyWithoutReplacing({ fd, close: async () => {} }, { directory: archive.handle, name });
    closeSync(fd);
    const next = openSync(join(work.path, "other"));
    isTaken = next === fd;
    if (isTaken) t.diagnostic(`the number was taken in turn ${turn + 1}`);
    try {
      assert.equal((await going).kind, "copied");
      assert.ok(bytes.equals(await readFile(join(archive.path, name))));
    } finally { closeSync(next); }
  }
  assert.ok(isTaken, "in no turn did the test's own file take the number");
});

test("an open file is refused as an entry is", { skip: open_.skip }, async (t) => {
  const place = await provingPlace();
  const { work, archive, file, copyOpen } = await opened(t, content(64 * MIB), place);
  const to = (name) => ({ directory: archive.handle, name });
  archive.write("taken", "old");
  assert.deepEqual(await copyOpen("taken"), { kind: "exists", sizes: { incoming: 64 * MIB, existing: 3 } });
  work.write("other", "other");
  const { entries: [own, other] } = await identifyEntries(work.handle, ["a", "other"]);
  assert.deepEqual(await copyOpen("b", { item: other.identity }), { kind: "otherItem" });
  assert.deepEqual(await copyOpen("b", { signal: AbortSignal.abort() }), { kind: "canceled" });
  const stop = new AbortController();
  const going = copyOpen("during", { signal: stop.signal });
  stop.abort();
  const during = await going;
  t.diagnostic(`canceled at once: ${during.kind}`);
  assert.ok(during.kind === "canceled" || during.isShared, JSON.stringify(during));
  assert.equal((await copyOpen("own", { item: own.identity })).kind, "copied");

  const unreadable = { kind: "failed", code: "EBADF", side: "from" };
  assert.deepEqual(await copyWithoutReplacing(work.handle, to("taken")), { kind: "notRegular" });
  const writeOnly = await open(join(work.path, "other"), constants.O_WRONLY);
  t.after(() => writeOnly.close());
  assert.deepEqual(await copyWithoutReplacing(writeOnly, to("taken")), unreadable);
  assert.deepEqual(await copyWithoutReplacing({ fd: -1, close: async () => {} }, to("taken")), unreadable);
  await file.close();
  assert.deepEqual(await copyOpen("taken"), unreadable);
  assert.deepEqual(archive.names(), during.kind === "copied" ? hex("during", "own", "taken") : hex("own", "taken"));
});

// These need no native module: they are refused before it is asked.
test("a mistake in the code rejects", async (t) => {
  const d = await folder(t);
  const entry = { directory: d.handle, name: "a" };
  await assert.rejects(copyWithoutReplacing({ directory: d.path, name: "a" }, entry), TypeError);
  await assert.rejects(copyWithoutReplacing({ fd: NaN, close: async () => {} }, entry), TypeError);
  await assert.rejects(copyWithoutReplacing(entry, { directory: NaN, name: "a" }), TypeError);
  await assert.rejects(copyWithoutReplacing(entry, { directory: d.handle, name: 1 }), TypeError);
  await assert.rejects(copyWithoutReplacing(entry, { directory: d.handle, name: "b" }, { item: "text" }), TypeError);
});

test("a folder is given the first one's permissions", { skip: needsNative("copyAttributes").skip }, async (t) => {
  const { work, archive } = await folders(t);
  mkdirSync(join(work.path, "Trips"), { mode: 0o750 });
  mkdirSync(join(archive.path, "Trips"), { mode: 0o700 });
  work.write("a", "");
  const [from, to, file] = await Promise.all([open(join(work.path, "Trips")), open(join(archive.path, "Trips")), open(join(work.path, "a"))]);
  t.after(() => Promise.all([from.close(), to.close(), file.close()]));
  assert.deepEqual(await copyAttributes(from, to), { kind: "copied", notKept: [] });
  assert.equal(statSync(join(archive.path, "Trips")).mode & 0o777, 0o750);
  assert.deepEqual(await copyAttributes(file, to), { kind: "failed", code: "ENOTDIR", side: "from" });
});
