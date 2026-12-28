// Holding items, through the package and the native module (the operation's own checks are Rust's:
// crates/core/src/fs/held.rs). In fresh folders where items have an identity, which are all folders
// where they can be held too; what a stick does is checked there.
import { test } from "node:test";
import assert from "node:assert/strict";
import { renameSync, rmSync } from "node:fs";
import { join } from "node:path";
import { holdEntries, moveWithoutReplacing, copyWithoutReplacing, releaseHeld } from "../src/index.ts";
import { folder, hex, provingPlace } from "./folder.mjs";
import { needsNative } from "./native.mjs";

const { reason, skip } = needsNative("holdEntries");

const volume = skip || reason ? undefined : await provingPlace();

test("the native module has the operation", { skip }, () => assert.equal(reason, undefined));

// Reported, not judged: the longest that the app's thread stood still while many items were held and
// let go.
test("1,000 and 10,000 items", { skip }, async (t) => {
  const d = await folder(t, volume);
  const names = Array.from({ length: 10_000 }, (_, i) => `p${i}.jpg`);
  names.forEach((name) => d.write(name, ""));
  for (const count of [1_000, 10_000]) {
    let last = performance.now();
    let longest = 0;
    const tick = () => {
      const now = performance.now();
      longest = Math.max(longest, now - last);
      last = now;
    };
    const timer = setInterval(tick, 1);
    const start = last;
    const hold = await holdEntries(d.handle, names.slice(0, count));
    tick();
    const [held, holding] = [performance.now() - start, longest];
    longest = 0;
    await hold.release();
    tick();
    clearInterval(timer);
    const made = hold.entries.filter((e) => e.kind === "held").length;
    t.diagnostic(`held ${made} of ${count} in ${held.toFixed(1)} ms, the thread stood ${holding.toFixed(1)} ms; let go, it stood ${longest.toFixed(1)} ms`);
  }
});

test("one answer for each name, and the directory's", { skip }, async (t) => {
  const d = await folder(t, volume);
  d.write("a", "a");
  const names = ["a", "none", "", "x/y", "\ud800"];
  const { directory, entries, release } = await holdEntries(d.handle, names);
  t.after(release);
  assert.deepEqual(entries.map((e) => e.kind), ["held", "missing", "invalidName", "invalidName", "invalidName"]);
  assert.equal(directory.kind, "held");
  assert.deepEqual(await directory.item.isAt(d.handle), { kind: "same" });
  assert.deepEqual(await entries[0].item.isAt(d.handle, "a"), { kind: "same" });
  assert.deepEqual(await entries[0].item.isAt(d.handle), { kind: "other" });
});

test("what is held is the same after a rename, and released is an answer of its own", { skip }, async (t) => {
  const d = await folder(t, volume);
  d.write("a", "a");
  const hold = await holdEntries(d.handle, ["a"]);
  const { item } = hold.entries[0];
  renameSync(join(d.path, "a"), join(d.path, "b"));
  assert.deepEqual(await item.isAt(d.handle, "b"), { kind: "same" });
  assert.deepEqual(await item.isAt(d.handle, "a"), { kind: "missing" });
  rmSync(join(d.path, "b"));
  d.write("b", "a");
  assert.deepEqual(await item.isAt(d.handle, "b"), { kind: "other" });
  await hold.release();
  await hold.release();
  assert.deepEqual(await item.isAt(d.handle, "b"), { kind: "released" });
});

test("the operations take a held item, and refuse another or a released one", { skip }, async (t) => {
  const d = await folder(t, volume);
  d.write("a", "a");
  d.write("b", "b");
  const hold = await holdEntries(d.handle, ["a"]);
  const { item } = hold.entries[0];
  const at = (name) => ({ directory: d.handle, name });
  assert.deepEqual(await moveWithoutReplacing(at("b"), at("c"), { item }), { kind: "otherItem" });
  assert.deepEqual(await copyWithoutReplacing(at("b"), at("c"), { item }), { kind: "otherItem" });
  assert.equal((await copyWithoutReplacing(at("a"), at("copy"), { item })).kind, "copied");
  assert.deepEqual(await moveWithoutReplacing(at("a"), at("c"), { item }), { kind: "moved" });
  assert.deepEqual(d.names(), hex("b", "c", "copy"));
  await hold.release();
  assert.deepEqual(await moveWithoutReplacing(at("c"), at("a"), { item }), { kind: "otherItem" });
});

test("a volume's holds are let go together, and a signal lets go of its own", { skip }, async (t) => {
  const d = await folder(t, volume);
  d.write("a", "a");
  const first = await holdEntries(d.handle, ["a"]);
  const second = await holdEntries(d.handle, ["a"]);
  const stop = new AbortController();
  const third = await holdEntries(d.handle, ["a"], { signal: stop.signal });
  stop.abort();
  // The release a signal starts runs on the thread pool; this one is queued behind it.
  await third.release();
  assert.deepEqual(await third.entries[0].item.isAt(d.handle, "a"), { kind: "released" });
  assert.deepEqual(await first.entries[0].item.isAt(d.handle, "a"), { kind: "same" });
  await releaseHeld(d.handle);
  for (const { entries: [entry] } of [first, second]) {
    assert.deepEqual(await entry.item.isAt(d.handle, "a"), { kind: "released" });
  }
  await assert.rejects(holdEntries(d.handle, ["a"], { signal: stop.signal }), { name: "AbortError" });
});
