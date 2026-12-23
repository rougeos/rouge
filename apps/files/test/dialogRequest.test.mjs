import assert from "node:assert/strict";
import { getEventListeners } from "node:events";
import native from "node:fs";
import { mkdir, mkdtemp, readdir, rename, rm, symlink, utimes, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { dialogRequest } from "../src/dialogRequest.ts";
import { FolderCache } from "../src/folderCache.ts";

const open = { kind: "open" };
const several = { kind: "open", picks: "files", allowsSeveral: true };
const folder = { kind: "open", picks: "folders", allowsSeveral: false };
const save = { kind: "save", name: "Draft.txt" };

async function fixture(t) {
  const build = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(build, { recursive: true });
  const home = await mkdtemp(join(build, "files-chooser-"));
  const cache = new FolderCache(home);
  t.after(async () => {
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  await mkdir(join(home, "Work"));
  await writeFile(join(home, "Work", "note"), "");
  await writeFile(join(home, "photo"), "");
  await symlink("photo", join(home, "link"));
  return { cache, home };
}

function listed(request) {
  return new Promise(resolve => {
    const stop = request.subscribe(check);
    function check() {
      const state = request.get();
      if (state?.snapshot) {
        stop();
        resolve(state);
      }
    }
    check();
  });
}

test("two Save dialogs share only the listing and keep their own drafts during navigation", async t => {
  const { cache, home } = await fixture(t);
  const first = dialogRequest(cache, save, new AbortController().signal);
  const second = dialogRequest(cache, save, new AbortController().signal);
  const [a, b] = await Promise.all([listed(first), listed(second)]);
  assert.equal(a.snapshot, b.snapshot);
  first.update(a, { name: "My draft.txt", selected: ["Work"] });
  second.update(b, { name: "Another.txt", selected: ["photo"], direction: "descending" });
  const atHome = first.get();
  first.update(atHome, { path: "Work" });
  first.update(atHome, { name: "Late edit" });
  const child = await listed(first);
  assert.equal(child.name, "My draft.txt");
  assert.deepEqual(child.selected, []);
  assert.equal(child.direction, "ascending");
  assert.deepEqual(second.get().selected, ["photo"]);
  assert.equal(second.get().path, "");
  assert.equal(second.get().name, "Another.txt");
  await first.confirm(atHome);
  await second.confirm(child);
  await Promise.all([first.confirm(child), second.confirm(second.get())]);
  assert.deepEqual(await first.result, { kind: "confirmed", target: "Work/My draft.txt" });
  assert.deepEqual(await second.result, { kind: "confirmed", target: "Another.txt" });
  assert.deepEqual(await readdir(join(home, "Work")), ["note"]);
  assert.deepEqual((await readdir(home)).sort(), ["Work", "link", "photo"]);
});

test("an aborted caller never sees the first listing and cannot stop another reader", async t => {
  const { cache } = await fixture(t);
  const subscribe = cache.subscribe.bind(cache);
  const active = new Set();
  t.mock.method(cache, "subscribe", (path, notify) => {
    const stop = subscribe(path, notify);
    active.add(stop);
    return () => {
      assert.equal(active.delete(stop), true);
      stop();
    };
  });
  const lost = new AbortController();
  const kept = new AbortController();
  const first = dialogRequest(cache, save, lost.signal);
  const second = dialogRequest(cache, open, kept.signal);
  const events = [];
  first.subscribe(() => events.push(first.get()));
  assert.equal(active.size, 2);
  lost.abort();
  assert.equal(active.size, 1);
  assert.deepEqual(await first.result, { kind: "cancelled" });
  const state = await listed(second);
  assert.deepEqual(events, [undefined]);
  assert.equal(getEventListeners(lost.signal, "abort").length, 0);
  assert.equal(getEventListeners(kept.signal, "abort").length, 1);
  const alreadyGone = dialogRequest(cache, save, lost.signal);
  assert.equal(alreadyGone.get(), undefined);
  assert.deepEqual(await alreadyGone.result, { kind: "cancelled" });
  second.update(state, { selected: ["photo"] });
  const valid = second.get();
  const pending = second.confirm(valid);
  kept.abort();
  await pending;
  await second.confirm(valid);
  second.dispose();
  assert.deepEqual(await second.result, { kind: "cancelled" });
  assert.equal(second.get(), undefined);
  assert.equal(active.size, 0);
});

test("close two requests, then start afresh without accepting old callbacks", async t => {
  const { cache } = await fixture(t);
  const controller = new AbortController();
  const first = dialogRequest(cache, save, controller.signal);
  const second = dialogRequest(cache, open, controller.signal);
  const [a, b] = await Promise.all([listed(first), listed(second)]);
  first.cancel();
  first.dispose();
  second.dispose();
  second.cancel();
  assert.deepEqual(await first.result, { kind: "cancelled" });
  assert.deepEqual(await second.result, { kind: "failed" });
  assert.equal(getEventListeners(controller.signal, "abort").length, 0);
  const third = dialogRequest(cache, open, controller.signal);
  const state = await listed(third);
  first.update(a, { path: "Work" });
  await first.confirm(a);
  second.update(b, { selected: ["photo"] });
  assert.equal(third.get(), state);
  third.update(state, { selected: ["photo"] });
  const before = third.get();
  const pending = third.confirm(before);
  third.update(before, { selected: ["Work"] });
  await pending;
  assert.ok(third.get());
  third.update(third.get(), { path: "Work" });
  third.update(await listed(third), { selected: ["note"] });
  const chosen = third.get();
  await Promise.all([third.confirm(chosen), third.confirm(chosen)]);
  controller.abort();
  assert.deepEqual(await third.result, { kind: "confirmed", target: "Work/note" });
});

test("Save rejects invalid names, requires explicit replacement and forgets a stale confirmation", async t => {
  const { cache, home } = await fixture(t);
  const request = dialogRequest(cache, save, new AbortController().signal);
  await listed(request);
  for (const name of ["", ".", "..", "../photo", "\0ff", "\ud800", "Work", "link", "photo"]) {
    request.update(request.get(), { name });
    await request.confirm(request.get());
    assert.equal(request.get().name, name);
  }
  const existing = request.get();
  await rename(join(home, "photo"), join(home, "moved"));
  await request.confirm(existing, "replace");
  await cache.prepareForOpen("");
  assert.ok(request.get());
  request.update(request.get(), { name: "moved" });
  await request.confirm(request.get(), "replace");
  assert.deepEqual(await request.result, { kind: "confirmed", target: "moved" });
});

test("Open accepts one current regular row only, including an exact Linux byte key", async t => {
  const { cache, home } = await fixture(t);
  const key = process.platform === "linux" ? "\0ff" : "photo";
  if (process.platform === "linux") {
    await writeFile(Buffer.concat([Buffer.from(home + "/"), Buffer.from([255])]), "");
    await writeFile(join(home, "\\xFF"), "");
  }
  const request = dialogRequest(cache, open, new AbortController().signal);
  await listed(request);
  for (const selected of [[], ["Work"], ["link"], ["photo", "Work"], ["../photo"], ["missing"]]) {
    request.update(request.get(), { selected });
    await request.confirm(request.get());
    assert.ok(request.get());
  }
  const keys = [key];
  request.update(request.get(), { selected: keys });
  keys.length = 0;
  await request.confirm(request.get());
  assert.deepEqual(await request.result, { kind: "confirmed", target: key });
});

test("a failed folder visit cannot confirm and returning to Home starts a new visit", async t => {
  const { cache } = await fixture(t);
  const request = dialogRequest(cache, save, new AbortController().signal);
  const before = await listed(request);
  request.update(before, { path: "missing" });
  const missing = await listed(request);
  assert.equal(missing.snapshot.error, "ENOENT");
  await request.confirm(missing);
  request.update(missing, { path: "" });
  const current = await listed(request);
  await request.confirm(before);
  assert.equal(request.get(), current);
  await request.confirm(current);
  assert.deepEqual(await request.result, { kind: "confirmed", target: "Draft.txt" });
});

test("Replace must be confirmed again after a different file takes the same name", async t => {
  const { cache, home } = await fixture(t);
  await writeFile(join(home, "note.txt"), "original");
  await writeFile(join(home, "Work", "incoming"), "replacement");
  // Force distinct directory stamps and withhold all watcher notifications.
  await utimes(home, 1, 1);
  t.mock.method(native, "watch", () => { throw new Error("watch unavailable"); });
  syncBuiltinESMExports();
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
  const request = dialogRequest(cache, { kind: "save", name: "note.txt" }, new AbortController().signal);
  const prompt = await listed(request);
  await rename(join(home, "Work", "incoming"), join(home, "note.txt"));
  await request.confirm(prompt, "replace");
  assert.ok(request.get(), "a stale Replace must leave the chooser open");
  assert.notEqual(request.get(), prompt);
  assert.equal(request.get().snapshot.entries.find(row => row.name === "photo"),
    prompt.snapshot.entries.find(row => row.name === "photo"));
  // Another revalidation of the same directory must allow this new choice.
  await request.confirm(request.get(), "replace");
  assert.deepEqual(await request.result, { kind: "confirmed", target: "note.txt" });
});

test("Open validates every selected row in one listing without dropping or reordering names", async t => {
  const { cache, home } = await fixture(t);
  await writeFile(join(home, "other"), "");
  await mkdir(join(home, "Archive"));
  const files = dialogRequest(cache, several, new AbortController().signal);
  const directory = dialogRequest(cache, folder, new AbortController().signal);
  const single = dialogRequest(cache, { ...several, allowsSeveral: false }, new AbortController().signal);
  const [a, b] = await Promise.all([listed(files), listed(directory), listed(single)]);
  assert.equal(a.snapshot, b.snapshot);
  for (const [request, choices] of [
    [files, [[], ["photo", "link"], ["photo", "Work"], ["photo", "photo"], ["photo", "missing"], ["photo", "Work/note"]]],
    [directory, [[], ["link"], ["photo"], ["Work", "Archive"]]],
    [single, [["photo", "other"]]],
  ]) {
    for (const selected of choices) {
      request.update(request.get(), { selected });
      const shown = request.get();
      await request.confirm(shown);
      assert.equal(request.get(), shown);
    }
  }
  single.update(single.get(), { selected: ["other"] });
  await single.confirm(single.get());
  assert.deepEqual(await single.result, { kind: "confirmed", target: "other" });
  const selected = ["photo", "other"];
  files.update(files.get(), { selected });
  selected.reverse();
  directory.update(directory.get(), { selected: ["Work"] });
  await Promise.all([files.confirm(files.get()), directory.confirm(directory.get())]);
  assert.deepEqual(await files.result, { kind: "confirmed", targets: ["photo", "other"] });
  assert.deepEqual(await directory.result, { kind: "confirmed", target: "Work" });
});

test("a byte folder and its byte child keep their exact keys beside literal escapes", {
  skip: process.platform !== "linux",
}, async t => {
  const { cache, home } = await fixture(t);
  const raw = Buffer.concat([Buffer.from(home + "/"), Buffer.of(255)]);
  await mkdir(raw);
  await mkdir(join(home, "\\xFF"));
  await writeFile(Buffer.concat([raw, Buffer.of(47, 254)]), "");
  await writeFile(Buffer.concat([raw, Buffer.from("/\\xFE")]), "");
  const directory = dialogRequest(cache, folder, new AbortController().signal);
  directory.update(await listed(directory), { selected: ["\0ff"] });
  await directory.confirm(directory.get());
  assert.deepEqual(await directory.result, { kind: "confirmed", target: "\0ff" });
  const files = dialogRequest(cache, several, new AbortController().signal);
  files.update(await listed(files), { path: "\0ff" });
  files.update(await listed(files), { selected: ["\\xFE", "\0fe"] });
  await files.confirm(files.get());
  assert.deepEqual(await files.result, { kind: "confirmed", targets: ["\0ff/\\xFE", "\0ff/\0fe"] });
});

for (const change of ["selection", "listing"]) {
  test("a changed " + change + " during confirmation leaves the entire choice open", async t => {
    const { cache, home } = await fixture(t);
    await writeFile(join(home, "other"), "");
    await utimes(home, 1, 1);
    const files = dialogRequest(cache, several, new AbortController().signal);
    files.update(await listed(files), { selected: ["photo", "other"] });
    const shown = files.get();
    const gate = Promise.withResolvers();
    const check = cache.prepareForOpen.bind(cache);
    t.mock.method(cache, "prepareForOpen", async path => { await gate.promise; await check(path); });
    const pending = files.confirm(shown);
    if (change === "selection") files.update(shown, { selected: ["photo"] });
    else await rename(join(home, "Work", "note"), join(home, "other"));
    gate.resolve();
    await pending;
    assert.ok(files.get());
    assert.notEqual(files.get(), shown);
    files.update(files.get(), { selected: ["photo"] });
    await files.confirm(files.get());
    assert.deepEqual(await files.result, { kind: "confirmed", targets: ["photo"] });
  });
}

test("Open accepts 1,000 files and leaves 1,001 selected without confirming a subset", async t => {
  const { cache, home } = await fixture(t);
  const names = Array.from({ length: 1_001 }, (_, i) => "item-" + (1_000 - i));
  for (const name of names) await writeFile(join(home, name), "");
  const files = dialogRequest(cache, several, new AbortController().signal);
  files.update(await listed(files), { selected: names });
  const prepare = t.mock.method(cache, "prepareForOpen");
  const shown = files.get();
  await files.confirm(shown);
  assert.equal(files.get(), shown);
  assert.deepEqual(shown.selected, names);
  assert.equal(prepare.mock.callCount(), 0);
  const selected = names.slice(1);
  files.update(shown, { selected });
  await files.confirm(files.get());
  assert.deepEqual(await files.result, { kind: "confirmed", targets: selected });
  assert.equal(prepare.mock.callCount(), 1);
});
