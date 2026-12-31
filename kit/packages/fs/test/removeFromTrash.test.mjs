// Removing one confirmed item from the Trash, through the package and the native module (the
// operation's own checks are Rust's: crates/core/src/fs/remove/tests.rs). Every folder is made here
// under the temporary folder or the memory file system: a real Trash is never opened.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, readdirSync, renameSync, writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { join } from "node:path";
import { identifyEntries, moveToTrash, readTrashRecord, removeFromTrash } from "../src/index.ts";
import { folder, provingPlace } from "./folder.mjs";
import { needsNative } from "./native.mjs";

const { reason, skip } = needsNative("removeFromTrash");
// Removing is Linux's alone, on a volume that gives identities.
const place = process.platform === "linux" ? await provingPlace() : undefined;
const options = { skip: skip || (place ? false : "needs Linux and a volume with identities") };

/** A person's folder and an empty Trash, made up. */
async function home(t) {
  const work = await folder(t, place);
  const trash = await folder(t, place);
  const files = join(trash.path, "files");
  const info = join(trash.path, "info");
  mkdirSync(files);
  mkdirSync(info);
  const handles = { files: await open(files), info: await open(info) };
  t.after(() => Promise.all([handles.files.close(), handles.info.close()]));
  return {
    work, trash, files, info,
    /** Trashes `work/name` and gives what a person would be asked about. */
    discard: async name => {
      const result = await moveToTrash({ directory: work.handle, name }, trash.handle, { path: name, deletedAt: new Date() });
      assert.equal(result.kind, "trashed", JSON.stringify(result));
      const [own] = (await identifyEntries(handles.files, [name])).entries;
      const [record] = (await identifyEntries(handles.info, [`${name}.trashinfo`])).entries;
      return { item: own.identity, record: record.identity };
    },
  };
}

test("the native module has the operation", { skip }, () => assert.equal(reason, undefined));

test("a confirmed folder goes with its record", options, async t => {
  const h = await home(t);
  mkdirSync(join(h.work.path, "f"));
  writeFileSync(join(h.work.path, "f", "a"), "a");
  const confirmed = await h.discard("f");
  const seen = [];
  const result = await removeFromTrash(h.trash.handle, "f", { ...confirmed, onProgress: p => seen.push(p) });
  assert.deepEqual(result, { kind: "removed", entries: 2, isRecordLeft: false });
  assert.deepEqual(seen.at(-1), { removed: 2, listed: 2 });
  assert.deepEqual([readdirSync(h.files), readdirSync(h.info)], [[], []]);
  assert.deepEqual(await removeFromTrash(h.trash.handle, "f", confirmed), { kind: "missing" });
});

test("another item under the name stays, and a signal that is aborted removes nothing", options, async t => {
  const h = await home(t);
  h.work.write("a", "confirmed");
  const confirmed = await h.discard("a");
  const stop = new AbortController();
  stop.abort();
  const stopped = await removeFromTrash(h.trash.handle, "a", { ...confirmed, signal: stop.signal });
  assert.equal(stopped.kind, "stopped");
  assert.equal(stopped.isMarked, false);
  writeFileSync(join(h.work.path, "other"), "other");
  renameSync(join(h.work.path, "other"), join(h.files, "a"));
  const result = await removeFromTrash(h.trash.handle, "a", confirmed);
  assert.equal(result.kind, "changed");
  assert.equal(readFileSync(join(h.files, "a"), "utf8"), "other");
});

test("a stop says how much went and whether the record says so, and the rest goes when asked again", options, async t => {
  const h = await home(t);
  mkdirSync(join(h.work.path, "f"));
  writeFileSync(join(h.work.path, "f", "a"), "a");
  writeFileSync(join(h.work.path, "f", "b"), "b");
  const confirmed = await h.discard("f");
  const stop = new AbortController();
  // A listener added before the call, which stops the event for the ones after it.
  stop.signal.addEventListener("abort", event => event.stopImmediatePropagation());
  stop.abort();
  const stopped = await removeFromTrash(h.trash.handle, "f", { ...confirmed, signal: stop.signal });
  assert.deepEqual([stopped.kind, stopped.removed, stopped.isMarked], ["stopped", 0, false]);
  assert.deepEqual(readdirSync(join(h.files, "f")).sort(), ["a", "b"]);
  const record = await readTrashRecord(h.trash.handle, "f");
  assert.equal(record.isPartial, false);
  assert.equal((await removeFromTrash(h.trash.handle, "f", confirmed)).kind, "removed");
});
