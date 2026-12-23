// The lasting identity of an item, through the package and the native module (the operation's own
// checks are Rust's: crates/core/src/fs/identity.rs). In fresh folders under the system's temporary
// folder or, where that file system gives no identity (a container's), the memory file system.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, renameSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { identifyEntries } from "../src/index.ts";
import { folder } from "./folder.mjs";
import { needsNative } from "./native.mjs";

const { reason, skip } = needsNative("identifyEntries");

let volume;
if (!skip && !reason) {
  for (const path of [tmpdir(), "/dev/shm"]) {
    const handle = await open(path).catch(() => undefined);
    const own = handle && (await identifyEntries(handle, [])).directory;
    await handle?.close();
    if (own?.kind === "identified") {
      volume = path;
      break;
    }
  }
}

const hex = (answer) => {
  assert.equal(answer.kind, "identified", JSON.stringify(answer));
  return Buffer.from(answer.identity).toString("hex");
};
const one = async (d, name) => (await identifyEntries(d.handle, [name])).entries[0];

test("the native module has the operation", { skip }, () => assert.equal(reason, undefined));
test("a volume here gives identities", { skip }, () => assert.notEqual(volume, undefined));

test("it stays through an edit in place and a rename, and a file that replaces another has its own", { skip }, async (t) => {
  const d = await folder(t, volume);
  d.write("a", "one");
  const first = hex(await one(d, "a"));
  writeFileSync(join(d.path, "a"), "two, and longer");
  assert.equal(hex(await one(d, "a")), first);
  renameSync(join(d.path, "a"), join(d.path, "é"));
  assert.equal(hex(await one(d, "é")), first);
  assert.equal(hex(await one(d, Buffer.from("é"))), first);
  d.write("a", "one");
  assert.notEqual(hex(await one(d, "a")), first);
  rmSync(join(d.path, "é"));
  d.write("é", "two, and longer");
  assert.notEqual(hex(await one(d, "é")), first);
});

test("the directory and one answer for each name, in order", { skip }, async (t) => {
  const d = await folder(t, volume);
  d.write("a", "a");
  mkdirSync(join(d.path, "sub"));
  symlinkSync("a", join(d.path, "link"));
  const names = ["sub", "none", "", "..", "x/y", "a\0", "\ud800", "a", "link", "sub"];
  const { directory, entries } = await identifyEntries(d.handle, names);
  assert.deepEqual(entries.map((e) => e.kind), [
    "identified", "missing", "invalidName", "invalidName", "invalidName", "invalidName", "invalidName", "identified", "identified", "identified",
  ]);
  assert.equal(hex(entries[0]), hex(entries[9]));
  assert.equal(new Set([directory, entries[0], entries[7], entries[8]].map(hex)).size, 4);
  const sub = await open(join(d.path, "sub"));
  t.after(() => sub.close());
  assert.equal(hex((await identifyEntries(sub.fd, [])).directory), hex(entries[0]));
  // Bytes of its own, not a view of the whole call's.
  assert.equal(entries[7].identity.buffer.byteLength, entries[7].identity.length);
});

test("where nothing proves an item it is unavailable, with the reason", { skip: skip || (process.platform !== "linux" && "/proc is Linux's") }, async (t) => {
  const proc = await open("/proc/self");
  t.after(() => proc.close());
  const none = { kind: "unavailable", reason: "fileSystem" };
  assert.deepEqual(await identifyEntries(proc, ["status", ".."]), { directory: none, entries: [none, { kind: "invalidName" }] });
  const dev = await open("/dev");
  t.after(() => dev.close());
  assert.deepEqual((await identifyEntries(dev, ["shm"])).entries, [{ kind: "unavailable", reason: "otherMount" }]);
});

test("the directory may be closed at once, and a closed one is refused", { skip }, async (t) => {
  const d = await folder(t, volume);
  d.write("a", "a");
  const handle = await open(d.path);
  const answer = identifyEntries(handle, ["a"]);
  const closed = handle.close();
  assert.equal(hex((await answer).entries[0]), hex(await one(d, "a")));
  await closed;
  const refused = { kind: "failed", code: "EBADF" };
  assert.deepEqual(await identifyEntries(1_000_000, ["a", "b"]), { directory: refused, entries: [refused, refused] });
});

test("a mistake in the code rejects", { skip }, async (t) => {
  const d = await folder(t, volume);
  await assert.rejects(identifyEntries(d.path, []), TypeError);
  await assert.rejects(identifyEntries(NaN, []), TypeError);
  await assert.rejects(identifyEntries(d.handle, [1]), TypeError);
});

test("1, 100 and 12,000 names", { skip }, async (t) => {
  const d = await folder(t, volume);
  const names = Array.from({ length: 12_000 }, (_, i) => `Item ${i}.txt`);
  names.forEach((name) => d.write(name, ""));
  for (const count of [1, 100, 12_000]) {
    // The longest the JavaScript thread was held: what an app's own work would wait.
    let held = 0, last = performance.now(), isOver = false;
    const beat = () => {
      const now = performance.now();
      held = Math.max(held, now - last);
      last = now;
      if (!isOver) setImmediate(beat);
    };
    setImmediate(beat);
    const start = performance.now();
    const { entries } = await identifyEntries(d.handle, names.slice(0, count));
    const took = performance.now() - start;
    await new Promise(setImmediate);
    isOver = true;
    t.diagnostic(`${count} names: ${took.toFixed(1)} ms, the thread held ${held.toFixed(1)} ms at most`);
    assert.equal(new Set(entries.map(hex)).size, count);
  }
});
