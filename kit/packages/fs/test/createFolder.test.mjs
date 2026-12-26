// Making a folder and having it open, through the package and the native module (the operation's own
// checks, with another program that swaps the folder, are Rust's: crates/core/src/fs/folder.rs).
// Everything happens in a fresh folder, removed at the end. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { fstatSync, mkdirSync, readFileSync, readdirSync, renameSync, statSync, symlinkSync } from "node:fs";
import { open } from "node:fs/promises";
import { join } from "node:path";
import { copyWithoutReplacing, createFolder, identifyEntries, renameWithoutReplacing } from "../src/index.ts";
import { folder, hex, provingPlace } from "./folder.mjs";
import { needsNative } from "./native.mjs";

const { reason, skip } = needsNative("createFolder");
const place = skip ? undefined : await provingPlace();
const linux = skip || (process.platform !== "linux" && "Linux only");

/** Makes a folder, which must succeed, and closes it after the check. */
async function make(t, directory, name, options) {
  const made = await createFolder(directory, name, options);
  assert.equal(made.kind, "created", JSON.stringify(made));
  t.after(() => made.folder.close());
  return made.folder;
}

test("the native module has the operation", { skip }, () => assert.equal(reason, undefined));

test("a folder is made and is open, for everyone the mask lets in or for the person alone", { skip: linux }, async (t) => {
  const d = await folder(t, place);
  const own = await make(t, d.handle, "own", { mode: 0o700 });
  assert.equal(fstatSync(own.fd).ino, statSync(join(d.path, "own")).ino);
  assert.equal(fstatSync(own.fd).mode & 0o777, 0o700);
  const plain = await make(t, d.handle.fd, "é");
  mkdirSync(join(d.path, "node's"));
  assert.equal(fstatSync(plain.fd).mode, statSync(join(d.path, "node's")).mode);
  assert.deepEqual(d.names(), hex("own", "é", "node's"));
});

test("the parent may be closed as soon as the call has returned", { skip: linux }, async (t) => {
  const d = await folder(t, place);
  const parent = await open(d.path);
  const made = createFolder(parent, "a");
  await parent.close();
  const { kind, folder: a } = await made;
  assert.equal(kind, "created");
  await a.close();
  assert.equal(a.fd, -1);
  assert.deepEqual(await createFolder(a, "b"), { kind: "failed", code: "EBADF" });
});

test("the open folder is taken as it is by the other operations, whatever has its name", { skip: linux }, async (t) => {
  const d = await folder(t, place);
  d.write("file", "text");
  const top = await make(t, d.handle, "top", { mode: 0o700 });
  renameSync(join(d.path, "top"), join(d.path, "moved"));
  const raw = Buffer.from("caf\xe9", "latin1");
  const inner = await make(t, top, raw, { mode: 0o700 });
  const copied = await copyWithoutReplacing({ directory: d.handle, name: "file" }, { directory: inner, name: "file" });
  assert.equal(copied.kind, "copied");
  assert.deepEqual(await renameWithoutReplacing(inner, "file", "copy"), { kind: "renamed" });
  assert.equal(readFileSync(Buffer.concat([Buffer.from(join(d.path, "moved/")), raw, Buffer.from("/copy")]), "utf8"), "text");
  // The entry of the one is the other itself.
  const { directory } = await identifyEntries(inner, []);
  const { entries: [entry] } = await identifyEntries(top, [raw]);
  assert.equal(directory.kind, "identified");
  assert.deepEqual(entry, directory);
  // As an app lists an open folder.
  assert.deepEqual(readdirSync(`/proc/self/fd/${top.fd}`, { encoding: "buffer" }).map(n => n.toString("hex")), [raw.toString("hex")]);
});

test("a taken name is refused, whatever has it", { skip: linux }, async (t) => {
  const d = await folder(t, place);
  d.write("file", "theirs");
  mkdirSync(join(d.path, "folder"));
  symlinkSync("folder", join(d.path, "link"));
  symlinkSync("nowhere", join(d.path, "broken"));
  for (const name of ["file", "folder", "link", "broken"]) {
    assert.deepEqual(await createFolder(d.handle, name), { kind: "exists" }, name);
  }
  assert.deepEqual(d.names(), hex("file", "folder", "link", "broken"));
  assert.equal(d.read("file"), "theirs");
});

test("a name that is not one entry's, and a mistake in the code", { skip }, async (t) => {
  const d = await folder(t);
  for (const bad of ["", ".", "..", "a/b", "/a", "a\0", new Uint8Array(0), "a\ud800"]) {
    assert.deepEqual(await createFolder(d.handle, bad), { kind: "invalidName" }, JSON.stringify(bad));
  }
  await assert.rejects(createFolder(d.path, "a"), TypeError);
  await assert.rejects(createFolder(d.handle, 1), TypeError);
  for (const mode of [0, 0o077, 0o600, 0o1777, 7.5, "755", null]) {
    await assert.rejects(createFolder(d.handle, "a", { mode }), TypeError, String(mode));
  }
  assert.deepEqual(d.names(), []);
});

test("where nothing proves an item, and outside Linux, nothing is made", { skip }, async (t) => {
  const d = await folder(t);
  const { directory } = await identifyEntries(d.handle, []);
  if (process.platform === "linux" && directory.kind === "identified") {
    t.skip("the temporary folder proves its items");
    return;
  }
  assert.deepEqual(await createFolder(d.handle, "a"), { kind: "unsupported" });
  assert.deepEqual(d.names(), []);
});

// The native module cannot be made to answer these at will: a made-up one does.
test("what happened after the folder was made is told apart from what stopped it before", async (t) => {
  const real = globalThis.__kitHost;
  t.after(() => { globalThis.__kitHost = real; });
  const answered = async (answer) => {
    globalThis.__kitHost = { createFolder: async () => answer };
    return createFolder(0, "a");
  };
  assert.deepEqual(await answered({ kind: "unproven" }), { kind: "unproven", reason: "otherItem" });
  assert.deepEqual(await answered({ kind: "unproven", errno: 24 }), { kind: "unproven", reason: "failed", code: "EMFILE" });
  assert.deepEqual(await answered({ kind: "failed", errno: 13 }), { kind: "failed", code: "EACCES" });
  assert.deepEqual(await answered({ kind: "noSpace" }), { kind: "noSpace" });
  globalThis.__kitHost = {};
  await assert.rejects(createFolder(0, "a"), /older than @rouge-kit\/fs/);
});
