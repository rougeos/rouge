// A move to the Trash, the record it leaves and the way back, through the package and the native
// module (the operation's own checks are Rust's: crates/core/src/fs/trash.rs). Over Trash folders
// made here under the system's temporary folder: a real Trash is never opened.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, symlinkSync, writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { join } from "node:path";
import { identifyEntries, moveToTrash, putBack, readTrashRecord } from "../src/index.ts";
import { folder, hex } from "./folder.mjs";
import { needsNative } from "./native.mjs";

const { reason, skip } = needsNative("moveToTrash");

const deletedAt = new Date(2026, 1, 3, 4, 5, 6);
const AT = "2026-02-03T04:05:06";

/** A person's folder and an empty Trash, made up. */
async function home(t) {
  const work = await folder(t);
  const trash = await folder(t);
  const files = join(trash.path, "files");
  const info = join(trash.path, "info");
  mkdirSync(files);
  mkdirSync(info);
  return {
    work, trash, files, info,
    trashed: async (name, path = name) => {
      const result = await moveToTrash({ directory: work.handle, name }, trash.handle, { path, deletedAt });
      assert.equal(result.kind, "trashed", JSON.stringify(result));
      return Buffer.from(result.name).toString();
    },
    left: () => [...readdirSync(files), ...readdirSync(info)],
  };
}

test("the native module has the operations", { skip }, () => assert.equal(reason, undefined));

test("an item goes with its record and comes back", { skip }, async (t) => {
  const h = await home(t);
  h.work.write("Map é.jpg", "map");
  const before = await identifyEntries(h.work.handle, ["Map é.jpg"]);
  assert.equal(await h.trashed("Map é.jpg", "Trips/Map é.jpg"), "Map é.jpg");
  assert.deepEqual(h.work.names(), []);
  assert.equal(readFileSync(join(h.files, "Map é.jpg"), "utf8"), "map");
  assert.match(readFileSync(join(h.info, "Map é.jpg.trashinfo"), "utf8"), /^\[Trash Info\]\nPath=Trips\/Map%20%C3%A9\.jpg\nDeletionDate=2026-02-03T04:05:06\n/);
  const { kind, path, deletedAt: at, parent, item } = await readTrashRecord(h.trash.handle, "Map é.jpg");
  assert.deepEqual([kind, Buffer.from(path).toString(), at], ["read", "Trips/Map é.jpg", AT]);
  // Bytes where the volume gives identities, and undefined where it does not.
  const identity = (answer) => answer.kind === "identified" ? Buffer.from(answer.identity).toString("hex") : undefined;
  const given = (bytes) => bytes && Buffer.from(bytes).toString("hex");
  assert.deepEqual([given(parent), given(item)], [identity(before.directory), identity(before.entries[0])]);
  t.diagnostic(`the record has ${item ? "both identities" : "no identities: this volume gives none"}`);
  const back = await putBack(h.trash.handle, "Map é.jpg", { directory: h.work.handle, name: "Map é.jpg" }, { item });
  assert.deepEqual(back, { kind: "restored", isRecordLeft: false });
  assert.equal(h.work.read("Map é.jpg"), "map");
  assert.deepEqual(h.left(), []);
});

test("equal names each keep their item and record", { skip }, async (t) => {
  const h = await home(t);
  for (const [i, name] of ["Map.jpg", "Map 2.jpg", "Map 3.jpg"].entries()) {
    h.work.write("Map.jpg", `map ${i}`);
    assert.equal(await h.trashed("Map.jpg", `${i}/Map.jpg`), name);
    assert.equal(readFileSync(join(h.files, name), "utf8"), `map ${i}`);
    assert.equal(Buffer.from((await readTrashRecord(h.trash.handle, name)).path).toString(), `${i}/Map.jpg`);
  }
});

test("a selection at once: each item has its own answer", { skip }, async (t) => {
  const h = await home(t);
  const names = Array.from({ length: 200 }, (_, i) => `Item ${i}`);
  names.forEach((name) => h.work.write(name, name));
  const start = performance.now();
  const results = await Promise.all([...names, "none"].map((name) => moveToTrash({ directory: h.work.handle, name }, h.trash.handle, { path: name, deletedAt })));
  t.diagnostic(`200 items: ${(performance.now() - start).toFixed(0)} ms`);
  assert.deepEqual(results.pop(), { kind: "missing" });
  assert.deepEqual(results.map((r) => Buffer.from(r.name).toString()), names);
  assert.equal(h.left().length, 400);
});

test("a refusal leaves the item and its record where they are", { skip }, async (t) => {
  const h = await home(t);
  h.work.write("a", "old");
  await h.trashed("a");
  h.work.write("a", "new");
  const to = (name) => ({ directory: h.work.handle, name });
  assert.deepEqual(await putBack(h.trash.handle, "a", to("a")), { kind: "exists" });
  assert.deepEqual(await putBack(h.trash.handle, "a", to("b"), { item: new Uint8Array([1]) }), { kind: "otherItem" });
  assert.deepEqual(await putBack(h.trash.handle, "none", to("b")), { kind: "missing" });
  assert.deepEqual(await putBack(h.trash.handle, "../a", to("b")), { kind: "invalidName", name: "from" });
  assert.deepEqual(await putBack(h.trash.handle, "a", to("..")), { kind: "invalidName", name: "to" });
  assert.deepEqual(await putBack(h.trash.handle, "a", to("\ud800")), { kind: "invalidName", name: "to" });
  assert.equal(h.work.read("a"), "new");
  assert.equal(readFileSync(join(h.files, "a"), "utf8"), "old");
  assert.equal((await readTrashRecord(h.trash.handle, "a")).kind, "read");
  assert.deepEqual(await moveToTrash(to("."), h.trash.handle, { path: "a", deletedAt }), { kind: "invalidName" });
  // A folder that is no Trash.
  assert.deepEqual(await moveToTrash(to("a"), h.work.handle, { path: "a", deletedAt }), { kind: "noTrash" });
  assert.deepEqual(await putBack(h.work.handle, "a", to("b")), { kind: "noTrash" });
  assert.deepEqual(await readTrashRecord(h.work.handle, "a"), { kind: "noTrash" });
  assert.deepEqual(h.work.names(), hex("a"));
});

test("another program's record says what it has", { skip }, async (t) => {
  const h = await home(t);
  const read = async (text) => {
    writeFileSync(join(h.info, "a.trashinfo"), text);
    return readTrashRecord(h.trash.handle, "a");
  };
  const none = { parent: undefined, item: undefined, isPartial: false };
  assert.deepEqual(await readTrashRecord(h.trash.handle, "a"), { kind: "missing" });
  const outside = await read("[Trash Info]\nPath=/mnt/disk/a\nDeletionDate=2026-02-03T04:05:06\n");
  assert.deepEqual({ ...outside, path: Buffer.from(outside.path).toString() }, { kind: "read", path: "/mnt/disk/a", deletedAt: AT, ...none });
  assert.deepEqual(await read("[Trash Info]\nPath=../a\n"), { kind: "read", path: undefined, deletedAt: undefined, ...none });
  assert.deepEqual(await read("something else"), { kind: "unreadable" });
  symlinkSync("a.trashinfo", join(h.info, "link.trashinfo"));
  assert.deepEqual(await readTrashRecord(h.trash.handle, "link"), { kind: "unreadable" });
  assert.deepEqual(await readTrashRecord(h.trash.handle, "a/b"), { kind: "invalidName" });
});

test("the directories may be closed at once, and closed ones are refused", { skip }, async (t) => {
  const h = await home(t);
  h.work.write("a", "a");
  const [work, trash] = await Promise.all([open(h.work.path), open(h.trash.path)]);
  const going = moveToTrash({ directory: work, name: "a" }, trash.fd, { path: "a", deletedAt });
  const closed = Promise.all([work.close(), trash.close()]);
  assert.equal((await going).kind, "trashed");
  await closed;
  const gone = { kind: "failed", code: "EBADF" };
  assert.deepEqual(await moveToTrash({ directory: h.work.handle, name: "a" }, 1_000_000, { path: "a", deletedAt }), gone);
  assert.deepEqual(await putBack(1_000_000, "a", { directory: h.work.handle, name: "a" }), gone);
  assert.deepEqual(await readTrashRecord(1_000_000, "a"), gone);
  assert.ok(existsSync(join(h.files, "a")));
});

test("an item that was replaced is not trashed for the one that was seen", { skip }, async (t) => {
  const h = await home(t);
  h.work.write("a", "seen");
  const from = { directory: h.work.handle, name: "a" };
  const seen = (await identifyEntries(h.work.handle, ["a"])).entries[0];
  h.work.write("new", "saved since");
  renameSync(join(h.work.path, "new"), join(h.work.path, "a"));
  // On a volume without identities nothing proves the item, and the answer is the same.
  const item = seen.identity ?? new Uint8Array([1]);
  assert.deepEqual(await moveToTrash(from, h.trash.handle, { path: "a", deletedAt }, { item }), { kind: "otherItem" });
  assert.equal(h.work.read("a"), "saved since");
  assert.deepEqual(h.left(), []);
});

// These need no native module: they are refused before it is asked.
test("a mistake in the code rejects", async (t) => {
  const d = await folder(t);
  const from = { directory: d.handle, name: "a" };
  const move = (record, trash = d.handle) => moveToTrash(from, trash, record);
  for (const path of ["", "/a", "../a", "a/../b", "a\0"]) {
    await assert.rejects(move({ path, deletedAt }), RangeError, path);
  }
  await assert.rejects(move({ path: 1, deletedAt }), TypeError);
  await assert.rejects(move({ path: "a", deletedAt: AT }), TypeError);
  await assert.rejects(move({ path: "a", deletedAt: new Date(NaN) }), RangeError);
  await assert.rejects(move({ path: "a", deletedAt }, d.path), TypeError);
  await assert.rejects(moveToTrash(from, d.handle, { path: "a", deletedAt }, { item: null }), TypeError);
  await assert.rejects(putBack(d.handle, "a", from, { item: "00" }), TypeError);
  await assert.rejects(readTrashRecord(d.path, "a"), TypeError);
});
