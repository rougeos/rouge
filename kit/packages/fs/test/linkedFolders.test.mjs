// Which links lead to a folder inside another one, through the package and the native module (the
// operation's own checks are Rust's: crates/core/src/fs/links.rs). In fresh folders under the
// system's temporary folder, on Linux: elsewhere every answer is `unknown`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, symlinkSync } from "node:fs";
import { constants, open } from "node:fs/promises";
import { join } from "node:path";
import { linkedFolders } from "../src/index.ts";
import { folder } from "./folder.mjs";
import { needsNative } from "./native.mjs";

const { reason, skip: withoutModule } = needsNative("linkedFolders");
const skip = withoutModule || (process.platform !== "linux" && "links are looked at on Linux only");

/** A home with `Work/Maps` in it, and its open folder `Shown` with a link of each kind. */
async function home(t) {
  const d = await folder(t);
  mkdirSync(join(d.path, "Work/Maps"), { recursive: true });
  mkdirSync(join(d.path, "Shown"));
  d.write("plan.txt", "a plan");
  const links = { maps: "../Work/Maps", home: "..", file: "../plan.txt", outside: "/usr", broken: "../None", circle: "circle" };
  for (const [name, text] of Object.entries(links)) {
    symlinkSync(text, join(d.path, "Shown", name));
  }
  const shown = await open(join(d.path, "Shown"));
  t.after(() => shown.close());
  return { ...d, within: d.handle, shown };
}

test("the native module has the operation", { skip: withoutModule }, () => assert.equal(reason, undefined));

test("one answer for each name, in order", { skip }, async (t) => {
  const { shown, within } = await home(t);
  const names = ["file", "maps", Buffer.from("maps"), "home", "outside", "broken", "circle", "none", "", "a/b", "\ud800"];
  const answers = await linkedFolders(shown, names, { within });
  const maps = { kind: "folder", path: ["Work", "Maps"].map((name) => new Uint8Array(Buffer.from(name))) };
  const other = { kind: "other" };
  const invalid = { kind: "invalidName" };
  assert.deepEqual(answers.map((a) => (a.path ? { ...a, path: a.path.map((n) => new Uint8Array(n)) } : a)), [
    other, maps, maps, { kind: "folder", path: [] }, other, other, other, { kind: "missing" }, invalid, invalid, invalid,
  ]);
  assert.deepEqual(await linkedFolders(shown.fd, ["maps"], { within: within.fd }).then((a) => a[0].kind), "folder");
  assert.deepEqual(await linkedFolders(shown, [], { within }), []);
});

test("the path opens from the outer folder down, following no link", { skip }, async (t) => {
  const { shown, within, path } = await home(t);
  const [target] = await linkedFolders(shown, ["maps"], { within });
  let at = path;
  for (const name of target.path) {
    at = join(at, Buffer.from(name).toString());
    await (await open(at, constants.O_DIRECTORY | constants.O_NOFOLLOW)).close();
  }
  assert.equal(at, join(path, "Work/Maps"));
});

test("both folders may be closed as soon as there is a promise", { skip }, async (t) => {
  const { path } = await home(t);
  const [shown, within] = [await open(join(path, "Shown")), await open(path)];
  const answers = linkedFolders(shown, ["maps"], { within });
  await Promise.all([shown.close(), within.close()]);
  assert.equal((await answers)[0].kind, "folder");
});

test("an abort rejects at once with its reason, and the next call answers", { skip }, async (t) => {
  const { shown, within } = await home(t);
  const names = new Array(256).fill("maps");
  const why = new Error("the folder was left");
  const stop = new AbortController();
  const answers = linkedFolders(shown, names, { within, signal: stop.signal });
  stop.abort(why);
  await assert.rejects(answers, (error) => error === why);
  await assert.rejects(linkedFolders(shown, names, { within, signal: stop.signal }), (error) => error === why);
  const unused = new AbortController();
  assert.ok((await linkedFolders(shown, names, { within, signal: unused.signal })).every((a) => a.kind === "folder"));
});

test("a mistake in the code rejects", { skip: withoutModule }, async (t) => {
  const d = await folder(t);
  const within = d.handle;
  await assert.rejects(linkedFolders(d.path, [], { within }), TypeError);
  await assert.rejects(linkedFolders(d.handle, [], { within: d.path }), TypeError);
  await assert.rejects(linkedFolders(d.handle, [1], { within }), TypeError);
  await assert.rejects(linkedFolders(d.handle, new Array(257).fill("a"), { within }), RangeError);
});
