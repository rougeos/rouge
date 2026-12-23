// The rename that never replaces, through the package and the native module (the operation's own
// checks are Rust's: crates/core/src/fs.rs). Everything happens in a fresh folder under the
// system's temporary folder, removed at the end. Run with Node's type stripping.
//
// It needs the native module (KIT_ADDON, or the workspace's build). Without one, or with one built
// before the operation existed, the checks are skipped with the reason; where CI is set, as in the
// workflow, they fail instead, so that a green run there means they ran.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { pbkdf2 } from "node:crypto";
import { closeSync, constants, linkSync, mkdirSync, mkdtempSync, openSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { open, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { renameWithoutReplacing } from "../src/index.ts";

function missingModule() {
  try {
    return loadHost().renameWithoutReplacing ? undefined : "the native module is older than the operation";
  } catch (error) {
    return `no native module: ${error.message}`;
  }
}

const reason = missingModule();
const skip = process.env.CI ? false : (reason ?? false);
const root = mkdtempSync(join(tmpdir(), "kit-fs-test-"));
after(() => rmSync(root, { recursive: true, force: true }));

test("the native module has the operation", { skip }, () => assert.equal(reason, undefined));

/** A new folder, opened as the Files app opens one. */
async function folder(t) {
  const path = mkdtempSync(join(root, "d-"));
  const handle = await open(path, constants.O_DIRECTORY | constants.O_NOFOLLOW | constants.O_RDONLY);
  t.after(() => handle.close());
  const bytes = (name) => Buffer.concat([Buffer.from(path + "/"), Buffer.from(name)]);
  return {
    path, handle,
    write: (name, text) => writeFileSync(bytes(name), text, { flag: "wx" }),
    read: (name) => readFileSync(bytes(name), "utf8"),
    // Hexadecimal: a name need not be text.
    names: () => readdirSync(path, { encoding: "buffer" }).map((n) => n.toString("hex")).sort(),
  };
}
const hex = (...names) => names.map((n) => Buffer.from(n).toString("hex")).sort();

test("a file and a folder, by a handle and by a descriptor", { skip }, async (t) => {
  const d = await folder(t);
  d.write("a.txt", "a");
  mkdirSync(join(d.path, "old"));
  writeFileSync(join(d.path, "old", "inner"), "x");
  assert.deepEqual(await renameWithoutReplacing(d.handle, "a.txt", "é b.txt"), { kind: "renamed" });
  assert.deepEqual(await renameWithoutReplacing(d.handle.fd, "old", "new"), { kind: "renamed" });
  assert.deepEqual(d.names(), hex("é b.txt", "new"));
  assert.equal(d.read("é b.txt"), "a");
  assert.equal(readFileSync(join(d.path, "new", "inner"), "utf8"), "x");
});

test("an existing name keeps both items", { skip }, async (t) => {
  const d = await folder(t);
  d.write("a", "mine");
  d.write("b", "theirs");
  mkdirSync(join(d.path, "full"));
  writeFileSync(join(d.path, "full", "inner"), "x");
  // An empty folder is what a plain rename of a folder replaces.
  mkdirSync(join(d.path, "empty"));
  linkSync(join(d.path, "a"), join(d.path, "linked"));
  for (const [from, to] of [["a", "b"], ["full", "empty"], ["a", "empty"], ["full", "b"], ["a", "a"], ["a", "linked"]]) {
    assert.deepEqual(await renameWithoutReplacing(d.handle, from, to), { kind: "exists" }, `${from} to ${to}`);
  }
  assert.deepEqual(d.names(), hex("a", "b", "empty", "full", "linked"));
  assert.equal(d.read("a"), "mine");
  assert.equal(d.read("b"), "theirs");
  assert.deepEqual(readdirSync(join(d.path, "full")), ["inner"]);
  assert.deepEqual(readdirSync(join(d.path, "empty")), []);
});

test("a missing source", { skip }, async (t) => {
  const d = await folder(t);
  d.write("b", "b");
  assert.deepEqual(await renameWithoutReplacing(d.handle, "a", "c"), { kind: "missing" });
  assert.deepEqual(await renameWithoutReplacing(d.handle, "a", "b"), { kind: "missing" });
  assert.deepEqual(await renameWithoutReplacing(d.handle, "a", "a"), { kind: "missing" });
  assert.deepEqual(d.names(), hex("b"));
});

test("a name that is not one entry's is refused", { skip }, async (t) => {
  const d = await folder(t);
  mkdirSync(join(d.path, "sub"));
  d.write("a", "a");
  // The last is half of a surrogate pair: no UTF-8 of its own.
  for (const bad of ["", ".", "..", "sub/a", "/a", "a/", "a\0b", new Uint8Array(0), Buffer.from("sub/a"), "a\ud800"]) {
    assert.deepEqual(await renameWithoutReplacing(d.handle, bad, "z"), { kind: "invalidName", name: "from" }, JSON.stringify(bad));
    assert.deepEqual(await renameWithoutReplacing(d.handle, "a", bad), { kind: "invalidName", name: "to" }, JSON.stringify(bad));
  }
  assert.deepEqual(d.names(), hex("a", "sub"));
  assert.deepEqual(readdirSync(join(d.path, "sub")), []);
});

test("names that are not text are passed as their bytes", { skip: skip || (process.platform !== "linux" && "the Mac's file systems take only UTF-8 names") }, async (t) => {
  const d = await folder(t);
  const raw = Buffer.from([0x63, 0xe9, 0x20, 0xff, 0xfe]);
  // A view into a larger buffer, as a name cut out of a listing is.
  const other = new Uint8Array([0x61, 0x80, 0x81, 0x62]).subarray(1, 3);
  d.write(raw, "r");
  assert.deepEqual(await renameWithoutReplacing(d.handle, raw, other), { kind: "renamed" });
  assert.deepEqual(d.names(), hex(other));
  assert.deepEqual(await renameWithoutReplacing(d.handle, other, raw), { kind: "renamed" });
  d.write(other, "o");
  assert.deepEqual(await renameWithoutReplacing(d.handle, raw, other), { kind: "exists" });
  assert.equal(d.read(raw), "r");
  assert.equal(d.read(other), "o");
});

test("another reason is the system's code, with no path", { skip }, async (t) => {
  const d = await folder(t);
  d.write("a", "a");
  assert.deepEqual(await renameWithoutReplacing(d.handle, "a", "n".repeat(300)), { kind: "failed", code: "ENAMETOOLONG" });
  const file = openSync(join(d.path, "a"), "r");
  assert.deepEqual(await renameWithoutReplacing(file, "a", "b"), { kind: "failed", code: "ENOTDIR" });
  closeSync(file);
  const closed = await open(d.path, "r");
  await closed.close();
  assert.deepEqual(await renameWithoutReplacing(closed, "a", "b"), { kind: "failed", code: "EBADF" });
  assert.deepEqual(d.names(), hex("a"));
});

test("a mistake in the caller's code rejects", { skip }, async (t) => {
  const d = await folder(t);
  for (const directory of [d.path, undefined, null, {}, NaN, 1.5, 2 ** 32 + d.handle.fd]) {
    await assert.rejects(renameWithoutReplacing(directory, "a", "b"), TypeError);
  }
  await assert.rejects(renameWithoutReplacing(d.handle, 1, "b"), TypeError);
  await assert.rejects(renameWithoutReplacing(d.handle, "a", [98]), TypeError);
});

// Node's thread pool has four threads: with more calls waiting than that, the descriptor is closed,
// and its number given to another folder, before most of them run.
test("a directory closed right after the call is still the one used", { skip }, async (t) => {
  const d = await folder(t);
  const decoy = await folder(t);
  const names = Array.from({ length: 200 }, (_, i) => `n${i}`);
  for (const n of names) {
    d.write(n, "right");
    decoy.write(n, "wrong");
  }
  const fd = openSync(d.path, "r");
  const calls = names.map((n) => renameWithoutReplacing(fd, n, `${n}-new`));
  closeSync(fd);
  const reused = openSync(decoy.path, "r");
  assert.equal(reused, fd, "the number was not given again: nothing is checked");
  assert.deepEqual(new Set((await Promise.all(calls)).map((r) => r.kind)), new Set(["renamed"]));
  closeSync(reused);
  assert.deepEqual(d.names(), hex(...names.map((n) => `${n}-new`)));
  assert.deepEqual(decoy.names(), hex(...names));
});

test("a name another writer creates meanwhile is never replaced", { skip }, async (t) => {
  const d = await folder(t);
  const seen = { renamed: 0, exists: 0 };
  for (let round = 0; round < 1000; round++) {
    d.write("src", `source ${round}`);
    const create = () => writeFile(join(d.path, "dst"), `theirs ${round}`, { flag: "wx" }).then(() => true, (e) => {
      assert.equal(e.code, "EEXIST");
      return false;
    });
    // Both go to the thread pool, each first in every other round.
    const first = round % 2 ? create() : undefined;
    const rename = renameWithoutReplacing(d.handle, "src", "dst");
    const [result, isCreated] = await Promise.all([rename, first ?? create()]);
    seen[result.kind]++;
    if (isCreated) {
      assert.deepEqual([result.kind, d.read("src"), d.read("dst")], ["exists", `source ${round}`, `theirs ${round}`]);
    } else {
      assert.deepEqual([result.kind, d.names(), d.read("dst")], ["renamed", hex("dst"), `source ${round}`]);
    }
    for (const n of readdirSync(d.path)) {
      rmSync(join(d.path, n));
    }
  }
  t.diagnostic(`1000 rounds: ${JSON.stringify(seen)}`);
  assert.ok(seen.renamed > 0 && seen.exists > 0, JSON.stringify(seen));
});

// The pool's four threads are given longer work first: a call that ran on the JavaScript thread
// would have renamed the file by the time it returned.
test("the call runs on Node's thread pool, not on the JavaScript thread", { skip }, async (t) => {
  const d = await folder(t);
  d.write("a", "a");
  const busy = Array.from({ length: Number(process.env.UV_THREADPOOL_SIZE ?? 4) }, () => promisify(pbkdf2)("x", "y", 400_000, 64, "sha512"));
  const call = renameWithoutReplacing(d.handle, "a", "b");
  assert.deepEqual(d.names(), hex("a"));
  assert.deepEqual(await call, { kind: "renamed" });
  assert.deepEqual(d.names(), hex("b"));
  await Promise.all(busy);
});

// Not a guarantee of the operation: what a volume that ignores case answers is written in the
// package's README, and this line in the log is where it was seen.
test("only the case of a name changes", { skip }, async (t) => {
  const d = await folder(t);
  d.write("a.txt", "a");
  const result = await renameWithoutReplacing(d.handle, "a.txt", "A.txt");
  const names = readdirSync(d.path);
  t.diagnostic(`${process.platform}: a.txt to A.txt answers ${JSON.stringify(result)}, leaving ${JSON.stringify(names)}`);
  assert.deepEqual(result, { kind: "renamed" });
  assert.deepEqual(names, ["A.txt"]);
  assert.equal(d.read("A.txt"), "a");
});
