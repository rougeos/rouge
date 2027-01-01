import assert from "node:assert/strict";
import { getEventListeners } from "node:events";
import native from "node:fs";
import { mkdir, mkdtemp, readdir, rename, rm, symlink, utimes, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { MAX_NAMES } from "@rouge-kit/apps";
import { createElement as h, useMemo } from "react";
import { act, create } from "react-test-renderer";
import {
  chooserWindows, fileRequests, fileRequestServer, LiveDb, FilesWindows, FilesWindowContext,
  useWindowState, FolderCacheContext, useFolder, useTransferSelection,
} from "./chooserInput.mjs";
import { folderRows } from "../src/folderRows.ts";
import { TransferQueue } from "../src/transferQueue.ts";
import { dialogRequest } from "../src/dialogRequest.ts";
import { FolderCache } from "../src/folderCache.ts";

const open = { kind: "open" };
const several = { kind: "open", picks: "files", allowsSeveral: true };
const folder = { kind: "open", picks: "folders", allowsSeveral: false };
const save = { kind: "save", name: "Draft.txt" };

function mockWatch(t, watch) {
  t.mock.method(native, "watch", watch);
  syncBuiltinESMExports();
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
}

function withoutWatch(t) {
  mockWatch(t, () => { throw new Error("watch unavailable"); });
}

// macOS can report fixture creation after the first listing. That retires
// a preview row or a pending identity read during an otherwise valid choice.
// Keep the watch registered so resubscribing does not force another read.
function quietWatch(t) {
  mockWatch(t, () => ({ close() {}, on() {} }));
}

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

function listed(request, waitForMatches = true) {
  return new Promise(resolve => {
    const stop = request.subscribe(check);
    function check() {
      const state = request.get();
      if (state?.snapshot && (!waitForMatches || !state.isMatching)) {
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

test("an Open access edit keeps selection evidence but retires the old confirmation", async t => {
  quietWatch(t);
  const { cache } = await fixture(t);
  const entered = Promise.withResolvers();
  const finish = Promise.withResolvers();
  const item = { kind: "identified", identity: Uint8Array.of(1) };
  const identify = t.mock.fn(async () => ({ directory: item, entries: [item] }));
  const check = t.mock.fn(async () => true);
  check.mock.mockImplementationOnce(async (_, signal) => {
    entered.resolve(signal);
    return finish.promise;
  });
  const first = dialogRequest(cache, { ...several, access: "save" }, new AbortController().signal, undefined, { identify, check });
  const second = dialogRequest(cache, { ...several, access: "read" }, new AbortController().signal);
  const [a, b] = await Promise.all([listed(first), listed(second)]);
  assert.equal(a.snapshot, b.snapshot);
  const selected = first.update(a, { selected: ["photo"] });
  const pending = first.confirm(selected);
  const signal = await entered.promise;
  first.setAccess(selected, "read");
  assert.equal(signal.aborted, true);
  const edited = first.get();
  first.setAccess(selected, "save");
  second.setAccess(b, "save");
  assert.equal(first.get(), edited);
  assert.equal(edited.access, "read");
  assert.equal(second.get().access, "save");
  finish.resolve(true);
  await pending;
  assert.equal(first.get(), edited);
  await first.confirm(edited);
  assert.equal(identify.mock.callCount(), 1);
  assert.deepEqual(await first.result, { kind: "confirmed", targets: ["photo"], access: "read" });
  second.update(second.get(), { path: "Work" });
  assert.equal((await listed(second)).access, "save");
  second.cancel();
  for (const mode of [open, several, folder, save]) {
    const request = dialogRequest(cache, mode, new AbortController().signal);
    const shown = await listed(request);
    request.setAccess(shown, "save");
    assert.equal(request.get(), shown);
    assert.equal(shown.access, undefined);
    request.cancel();
  }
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
  withoutWatch(t);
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

test("served folders exclude Home and hidden top-level trees while local transfers can select hidden folders", async t => {
  quietWatch(t);
  const { cache, home } = await fixture(t);
  await mkdir(join(home, ".hidden", "Inside"), { recursive: true });
  await mkdir(join(home, "Work", ".git"));
  const request = dialogRequest(cache, { ...folder, allowsCurrentFolder: true, allowsSeveral: true }, new AbortController().signal);
  for (const [path, selected] of [
    ["", []], ["", [".hidden"]], ["", ["Work", ".hidden"]],
    [".hidden", []], [".hidden", ["Inside"]], [".hidden/Inside", []],
  ]) {
    request.update(await listed(request), { path });
    const shown = request.update(await listed(request), { selected });
    assert.equal(shown.snapshot.error, undefined);
    assert.equal(request.openChoice(shown), undefined);
    await request.confirm(shown);
    assert.equal(request.get(), shown);
  }
  request.update(request.get(), { path: "Work" });
  request.update(await listed(request), { selected: [".git"] });
  await request.confirm(request.get());
  assert.deepEqual(await request.result, { kind: "confirmed", targets: ["Work/.git"] });

  const local = dialogRequest(cache, folder, new AbortController().signal);
  local.update(await listed(local), { selected: [".hidden"] });
  await local.confirm(local.get());
  assert.deepEqual(await local.result, { kind: "confirmed", target: ".hidden" });
});

test("served folders check the first byte of a raw Home child", { skip: process.platform !== "linux" }, async t => {
  const { cache, home } = await fixture(t);
  const raw = Buffer.concat([Buffer.from(home + "/."), Buffer.of(255)]);
  await mkdir(raw);
  await mkdir(Buffer.concat([raw, Buffer.from("/Inside")]));
  await mkdir(Buffer.concat([Buffer.from(home + "/"), Buffer.of(255)]));
  const request = dialogRequest(cache, { ...folder, allowsCurrentFolder: true }, new AbortController().signal);
  const hidden = "\x002eff";
  request.update(await listed(request), { selected: [hidden] });
  assert.equal(request.openChoice(request.get()), undefined);
  request.update(request.get(), { path: hidden + "/Inside" });
  const inside = await listed(request);
  assert.equal(inside.snapshot.error, undefined);
  assert.equal(request.openChoice(inside), undefined);
  request.update(request.get(), { path: "" });
  request.update(await listed(request), { selected: ["\0ff"] });
  await request.confirm(request.get());
  assert.deepEqual(await request.result, { kind: "confirmed", target: "\0ff" });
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
  quietWatch(t);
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
  assert.equal(files.get(), undefined);
  assert.deepEqual(await files.result, { kind: "confirmed", targets: selected });
  assert.equal(prepare.mock.callCount(), 1);
});

test("Open choice reports the limit only for a current list of distinct visible files", async t => {
  quietWatch(t);
  const { cache, home } = await fixture(t);
  const files = Array.from({ length: 1000 }, (_, i) => `item-${i}.png`);
  for (const file of files) await writeFile(join(home, file), "");
  const gate = Promise.withResolvers();
  const request = dialogRequest(cache, { ...several, filters }, new AbortController().signal, async names => {
    await gate.promise;
    return { kind: "matched", matches: { fits: row => names[row].endsWith(".png") } };
  });
  request.setFilter(await listed(request, false), undefined);
  request.update(request.get(), { selected: [...files, "photo"] });
  const matching = request.get();
  assert.equal(request.openChoice(matching), undefined);
  gate.resolve();
  const large = await listed(request);
  assert.deepEqual(request.openChoice(large), { kind: "tooMany", limit: 1000 });
  for (const extra of ["Work", "link", "missing", files[0]]) {
    const mixed = request.update(request.get(), { selected: [...files, extra] });
    assert.equal(request.openChoice(mixed), undefined);
    await request.confirm(mixed);
    assert.equal(request.get(), mixed);
  }
  assert.equal(request.openChoice(large), undefined);
  request.update(request.get(), { selected: large.selected });
  request.setFilter(request.get(), 0);
  const narrowed = request.get();
  assert.deepEqual(request.openChoice(narrowed), { kind: "eligible" });
  await request.confirm(narrowed);
  assert.equal(request.get(), undefined);
  assert.deepEqual(await request.result, { kind: "confirmed", targets: files, filter: 0 });
});

const filters = [
  { name: "Pictures", kinds: ["image/*"], patterns: ["*.[iI][cC][oO]"] },
  { name: "Pictures", kinds: ["image/png"], patterns: [] },
];

test("one match covers both menu indexes, switching keeps only visible choices in their original order", async t => {
  quietWatch(t);
  const { cache, home } = await fixture(t);
  await writeFile(join(home, "a.png"), "");
  await writeFile(join(home, "b.png"), "");
  await writeFile(join(home, "a.ICO"), "");
  const match = t.mock.fn(async (names, choices) => {
    assert.deepEqual([...names].sort(), ["a.ICO", "a.png", "b.png", "photo"]);
    assert.deepEqual(choices, filters);
    const answers = new Map([["a.ICO", [0]], ["a.png", [0, 1]], ["b.png", [0, 1]]]);
    return { kind: "matched", matches: { fits: (row, index) => answers.get(names[row])?.includes(index) } };
  });
  const service = fileRequests({ requestDialog: (choice, caller) => dialogRequest(cache, choice, caller, match) });
  const answer = service.choose({ ...several, id: "open", filters }, new AbortController().signal);
  const request = service.dialog("open");
  const first = await listed(request);
  assert.equal(first.filter, 0);
  assert.equal(first.snapshot, cache.get(""));
  assert.deepEqual(first.visible.entries.map(row => row.name).sort(), ["Work", "a.ICO", "a.png", "b.png", "link"]);
  request.update(first, { selected: ["b.png", "a.ICO", "a.png"] });
  const shown = request.get();
  const pending = request.confirm(shown);
  request.setFilter(shown, 1);
  await pending;
  const second = request.get();
  assert.deepEqual(second.selected, ["b.png", "a.png"]);
  request.setFilter(shown, 0);
  request.setFilter(second, 2);
  assert.equal(request.get(), second);
  assert.equal(match.mock.callCount(), 1);
  await request.confirm(second);
  assert.equal(request.get(), undefined);
  assert.deepEqual(await answer, { kind: "confirmed", targets: ["b.png", "a.png"], filter: 1 });
});

test("a mismatched hint starts at zero and an explicit All Files choice returns no index", async t => {
  const { cache } = await fixture(t);
  const request = dialogRequest(cache, { ...open, filters, filter: 9 }, new AbortController().signal,
    async () => ({ kind: "matched", matches: { fits: () => false } }));
  const first = await listed(request);
  assert.equal(first.filter, 0);
  request.setFilter(first, undefined);
  assert.equal(request.get().visible, first.snapshot);
  request.update(request.get(), { selected: ["photo"] });
  assert.equal(await request.confirm(request.get()), undefined);
  assert.deepEqual(await request.result, { kind: "confirmed", target: "photo" });
});

test("a hidden Save conflict requires Replace after navigation and a filter change", async t => {
  const { cache } = await fixture(t);
  const request = dialogRequest(cache, { ...save, filters, filter: 1 }, new AbortController().signal,
    async () => ({ kind: "matched", matches: { fits: () => false } }));
  const first = await listed(request);
  assert.equal(first.filter, 1);
  request.update(first, { path: "Work", name: "note" });
  const child = await listed(request);
  request.setFilter(child, 0);
  const shown = request.get();
  assert.equal(shown.name, "note");
  assert.equal(shown.path, "Work");
  assert.deepEqual(shown.visible.entries, []);
  assert.equal(await request.confirm(shown), undefined);
  assert.equal(request.get(), shown);
  await request.confirm(shown, "replace");
  assert.deepEqual(await request.result, { kind: "confirmed", target: "Work/note", filter: 0 });
});

test("a pending match follows the latest filter, leaves folders available and cannot publish after leaving", async t => {
  const { cache } = await fixture(t);
  const caller = new AbortController();
  const work = [];
  const request = dialogRequest(cache, { ...open, filters }, caller.signal, (names, choices, { signal }) => {
    const gate = Promise.withResolvers();
    work.push({ signal, ...gate });
    return gate.promise;
  });
  const home = await listed(request, false);
  assert.ok(home.visible.entries.some(row => row.name === "Work"));
  request.update(home, { path: "Work" });
  assert.ok(work[0].signal.aborted);
  const child = await listed(request, false);
  request.setFilter(child, 1);
  work[0].resolve({ kind: "matched", matches: { fits: () => false } });
  work[1].resolve({ kind: "matched", matches: { fits: (_, index) => index === 1 } });
  const ready = await listed(request);
  assert.deepEqual(ready.visible.entries.map(row => row.name), ["note"]);
  request.update(ready, { path: "" });
  await listed(request, false);
  caller.abort();
  assert.ok(work[2].signal.aborted);
  work[2].resolve({ kind: "matched", matches: { fits: () => true } });
  assert.deepEqual(await request.result, { kind: "cancelled" });
  assert.equal(request.get(), undefined);
});

test("Kit batches count files alone and receive exact bytes beside a literal escape", async () => {
  const entries = Array.from({ length: MAX_NAMES - 1 }, (_, i) => ({ name: String(i), kind: "file" }));
  entries.push({ name: "Work", kind: "directory" }, { name: "\\xFF", kind: "file" }, { name: "\0ff", kind: "file" });
  const snapshot = { entries };
  const cache = { get: () => snapshot, subscribe: () => () => {}, prepareForOpen: async () => {} };
  const batches = [];
  const request = dialogRequest(cache, { ...several, filters }, new AbortController().signal, async names => {
    batches.push(names);
    return { kind: "matched", matches: { fits: row => row === names.length - 1 } };
  });
  const first = await listed(request);
  assert.deepEqual(batches.map(names => names.length), [MAX_NAMES, 1]);
  assert.equal(batches[0].at(-1), "\\xFF");
  assert.deepEqual(batches[1][0], Buffer.of(255));
  assert.deepEqual(first.visible.entries.map(entry => entry.name), ["Work", "\\xFF", "\0ff"]);
  request.update(first, { selected: ["\0ff", "\\xFF"] });
  await request.confirm(request.get());
  assert.deepEqual(await request.result, { kind: "confirmed", targets: ["\0ff", "\\xFF"], filter: 0 });
});

test("a listing refresh cannot turn a multi-file choice into a subset or reuse old matches", async () => {
  let refresh;
  let snapshot = { entries: ["x", "y"].map(name => ({ kind: "file", name })) };
  const cache = {
    get: () => snapshot,
    subscribe: (_, notify) => { refresh = notify; return () => {}; },
    prepareForOpen: async () => {},
  };
  const match = async () => ({ kind: "matched", matches: { fits: () => true } });
  const request = dialogRequest(cache, { ...several, filters }, new AbortController().signal, match);
  request.update(await listed(request), { selected: ["y", "x"] });
  snapshot = { entries: [snapshot.entries[0]] };
  refresh();
  assert.ok(request.get().isMatching);
  const current = await listed(request);
  assert.deepEqual(current.selected, ["y", "x"]);
  await request.confirm(current);
  assert.equal(request.get(), current);
  request.cancel();
});

test("a failed match cannot fall back to accepting a pending selection", async t => {
  const { cache } = await fixture(t);
  const gate = Promise.withResolvers();
  const request = dialogRequest(cache, { ...open, filters }, new AbortController().signal, () => gate.promise);
  request.update(await listed(request, false), { selected: ["photo"] });
  await request.confirm(request.get());
  gate.reject(new Error("match failed"));
  assert.deepEqual(await request.result, { kind: "failed" });
  assert.equal(request.get(), undefined);
});

test("All Files then a narrower filter during a refresh waits to prune the ordered selection", async () => {
  let refresh;
  const entries = ["a.png", "b.ico", "c.png"].map(name => ({ kind: "file", name }));
  let snapshot = { entries };
  const cache = {
    get: () => snapshot,
    subscribe: (_, notify) => { refresh = notify; return () => {}; },
    prepareForOpen: async () => {},
  };
  const answer = { kind: "matched", matches: { fits: (row, index) => index === 0 || row !== 1 } };
  const request = dialogRequest(cache, { ...several, filters }, new AbortController().signal, async () => answer);
  const ordered = ["c.png", "b.ico", "a.png"];
  request.update(await listed(request), { selected: ordered });
  snapshot = { entries };
  refresh();
  assert.ok(request.get().isMatching);
  request.setFilter(request.get(), undefined);
  assert.equal(request.get().visible, snapshot);
  request.setFilter(request.get(), 1);
  assert.deepEqual(request.get().selected, ordered);
  const current = await listed(request);
  assert.deepEqual(current.selected, ["c.png", "a.png"]);
  await request.confirm(current);
  assert.deepEqual(await request.result, { kind: "confirmed", targets: ["c.png", "a.png"], filter: 1 });
});

test("Open refuses a hidden row until the person switches to All Files", async t => {
  const { cache } = await fixture(t);
  const request = dialogRequest(cache, { ...open, filters }, new AbortController().signal,
    async () => ({ kind: "matched", matches: { fits: () => false } }));
  request.update(await listed(request), { selected: ["photo"] });
  const hidden = request.get();
  await request.confirm(hidden);
  assert.equal(request.get(), hidden);
  request.setFilter(hidden, undefined);
  await request.confirm(request.get());
  assert.deepEqual(await request.result, { kind: "confirmed", target: "photo" });
});

test("a narrower filter keeps the original evidence in selection order, even during the read", async t => {
  withoutWatch(t);
  const { cache, home } = await fixture(t);
  await writeFile(join(home, "a.png"), "");
  await writeFile(join(home, "b.png"), "");
  const match = async names => ({
    kind: "matched", matches: { fits: (row, filter) => filter === 0 || names[row].endsWith(".png") },
  });
  const began = Promise.withResolvers();
  const gate = Promise.withResolvers();
  const directory = { kind: "identified", identity: Uint8Array.of(9) };
  const entries = [1, 2, 3].map(value => ({ kind: "identified", identity: Uint8Array.of(value) }));
  const identify = t.mock.fn(async (_, names) => {
    began.resolve(names);
    await gate.promise;
    return { directory, entries };
  });
  const check = t.mock.fn(async () => true);
  const request = dialogRequest(cache, { ...several, filters, filter: 1 }, new AbortController().signal,
    match, { identify, check });
  const ordered = ["b.png", "photo", "a.png"];
  request.update(await listed(request), { selected: ordered });
  await request.confirm(request.get());
  assert.equal(identify.mock.callCount(), 0);
  assert.equal(check.mock.callCount(), 0);
  request.setFilter(request.get(), 0);
  request.update(request.get(), { selected: ordered });
  assert.deepEqual(await began.promise, ordered);
  const old = request.confirm(request.get());
  request.setFilter(request.get(), 1);
  const names = ["b.png", "a.png"];
  assert.deepEqual(request.get().selected, names);
  const current = request.confirm(request.get());
  gate.resolve();
  await Promise.all([old, current]);
  assert.equal(identify.mock.callCount(), 1);
  assert.equal(check.mock.callCount(), 1);
  assert.deepEqual(check.mock.calls[0].arguments[0], {
    path: "", names, identities: { directory, entries: [entries[0], entries[2]] },
  });
  assert.deepEqual(await request.result, { kind: "confirmed", targets: names, filter: 1 });
});

test("a filter change during refresh cannot take new evidence for a replacement", async t => {
  withoutWatch(t);
  const { cache, home } = await fixture(t);
  await writeFile(join(home, "a.png"), "");
  await writeFile(join(home, "b.png"), "");
  await utimes(home, 1, 1);
  const gate = Promise.withResolvers();
  let slow = false;
  const match = async names => {
    if (slow) await gate.promise;
    return { kind: "matched", matches: { fits: (row, filter) => filter === 0 || names[row].endsWith(".png") } };
  };
  const unavailable = { kind: "unavailable", reason: "fileSystem" };
  const identify = t.mock.fn(async (_, names) => ({ directory: unavailable, entries: names.map(() => unavailable) }));
  const check = t.mock.fn(async () => false);
  const request = dialogRequest(cache, { ...several, filters }, new AbortController().signal,
    match, { identify, check });
  const ordered = ["b.png", "photo", "a.png"];
  request.update(await listed(request), { selected: ordered });
  await request.confirm(request.get());
  assert.equal(check.mock.callCount(), 1);

  slow = true;
  await rename(join(home, "Work", "note"), join(home, "a.png"));
  await cache.prepareForOpen("");
  assert.ok(request.get().isMatching);
  request.setFilter(request.get(), undefined);
  request.setFilter(request.get(), 1);
  assert.deepEqual(request.get().selected, ordered);
  gate.resolve();
  const refreshed = await listed(request);
  assert.deepEqual(refreshed.selected, ["b.png", "a.png"]);
  assert.deepEqual(request.openChoice(refreshed), { kind: "reselect" });
  await request.confirm(refreshed);
  request.setFilter(request.get(), 0);
  await request.confirm(request.get());
  assert.equal(identify.mock.callCount(), 1);
  assert.equal(check.mock.callCount(), 1);
  request.update(request.get(), { selected: ["a.png"] });
  await request.confirm(request.get());
  assert.equal(identify.mock.callCount(), 2);
  assert.equal(check.mock.callCount(), 2);
  request.cancel();
});

test("Open begins with the exact suggested folder, and falls back inside Home without following links", async t => {
  const { cache, home } = await fixture(t);
  await symlink("Work", join(home, "alias"));
  const visit = t.mock.method(cache, "subscribe");
  for (const [folder, expected] of [
    [home + "/Work/", "Work"], [Buffer.from(home + "/Work"), "Work"], [home + "/", ""],
    [home + "/missing", ""], [home + "/photo", ""], [home + "/alias", ""],
    [home + "/alias/nested", ""], [home + "-other", ""], [home + "/../Work", ""],
  ]) {
    visit.mock.resetCalls();
    const request = dialogRequest(cache, { ...open, folder }, new AbortController().signal);
    const visits = [];
    request.subscribe(() => { if (request.get()?.snapshot) visits.push(request.get().path); });
    const first = await listed(request);
    assert.equal(first.path, expected);
    assert.deepEqual(visits, [expected]);
    if (expected) {
      assert.ok(visit.mock.calls.every(call => call.arguments[0] === expected));
      request.update(first, { selected: ["note"] });
      await request.confirm(request.get());
      assert.deepEqual(await request.result, { kind: "confirmed", target: "Work/note" });
    } else {
      assert.ok(visit.mock.calls.every(call => !call.arguments[0].includes("..")));
      request.cancel();
    }
  }
});

test("Save keeps an existing file together and prefers separate suggestions for a new file", async t => {
  const { cache, home } = await fixture(t);
  await mkdir(join(home, "Other"));
  await symlink("note", join(home, "Work", "alias"));
  const folder = join(home, "Other");
  const file = join(home, "Work", "new");
  for (const [hints, path, name] of [
    [{}, "", ""],
    [{ folder }, "Other", ""],
    [{ folder, file: join(home, "Work", "note"), name: "draft" }, "Work", "note"],
    [{ folder, file, name: "draft" }, "Other", "draft"],
    [{ folder, file }, "Other", "new"],
    [{ file }, "Work", "new"],
    [{ file, folder: join(home, "missing"), name: "draft" }, "Work", "draft"],
    [{ folder: join(home, "missing"), name: "draft" }, "", "draft"],
    [{ folder, file: join(home, "Work", "alias"), name: "draft" }, "Other", "draft"],
    [{ folder, file: join(home, "Work") }, "Other", ""],
    [{ folder, file: home + "-other/secret" }, "Other", ""],
    [{ file: home + "/Work/note/", name: "draft" }, "", "draft"],
  ]) {
    const request = dialogRequest(cache, { kind: "save", ...hints }, new AbortController().signal);
    const shown = await listed(request);
    assert.deepEqual([shown.path, shown.name], [path, name], JSON.stringify(hints));
    request.cancel();
  }
  assert.deepEqual(await readdir(folder), []);
});

test("a hinted Save uses the full destination across filters and requires a fresh Replace", async t => {
  const { cache, home } = await fixture(t);
  const service = fileRequests({ requestDialog: (choice, signal) => dialogRequest(cache, choice, signal,
    async () => ({ kind: "matched", matches: { fits: () => false } })) });
  const result = service.choose({ ...save, id: "save", file: join(home, "Work", "note"), filters },
    new AbortController().signal);
  const request = service.dialog("save");
  const first = await listed(request);
  assert.deepEqual([first.path, first.name], ["Work", "note"]);
  request.update(first, { name: "my draft" });
  request.setFilter(request.get(), 1);
  assert.equal(request.get().name, "my draft");
  request.update(request.get(), { name: "note" });
  const current = request.get();
  assert.deepEqual(current.visible.entries, []);
  await request.confirm(first, "replace");
  await request.confirm(current);
  assert.equal(request.get(), current);
  await request.confirm(current, "replace");
  assert.deepEqual(await result, { kind: "confirmed", target: "Work/note", filter: 1 });
});

test("a delayed file hint yields to edits, navigation or cancellation without affecting a second chooser", async t => {
  const { cache, home } = await fixture(t);
  await mkdir(join(home, "Other"));
  const service = fileRequests({ requestDialog: (choice, signal) => dialogRequest(cache, choice, signal) });
  const prepare = cache.prepareFolderHint.bind(cache);
  for (const action of ["type", "navigate", "cancel", "caller loss"]) {
    const gate = Promise.withResolvers();
    const started = Promise.withResolvers();
    const resumed = Promise.withResolvers();
    const probe = t.mock.method(cache, "prepareFolderHint", async (target, signal) => {
      const path = await prepare(target, signal);
      started.resolve(signal);
      await gate.promise;
      resumed.resolve();
      return path;
    });
    const caller = new AbortController();
    const result = service.choose({ ...save, id: "first", file: join(home, "Work", "new"), folder: home }, caller.signal);
    const request = service.dialog("first");
    const pin = await started.promise;
    assert.equal(request.get().snapshot, undefined);
    const second = service.choose({ ...save, id: "second" }, new AbortController().signal);
    const other = service.dialog("second");
    const untouched = await listed(other);
    if (action === "type") request.update(request.get(), { name: "typed" });
    if (action === "navigate") request.update(request.get(), { path: "Other" });
    if (action === "cancel") request.cancel();
    if (action === "caller loss") caller.abort();
    assert.ok(pin.aborted);
    const alive = action === "type" || action === "navigate";
    if (!alive) assert.deepEqual(await result, { kind: "cancelled" });
    const shown = alive ? await listed(request) : undefined;
    gate.resolve();
    await resumed.promise;
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(probe.mock.callCount(), 1);
    probe.mock.restore();
    assert.equal(request.get(), shown);
    assert.equal(other.get(), untouched);
    if (alive) {
      assert.deepEqual([shown.path, shown.name], action === "type" ? ["", "typed"] : ["Other", "Draft.txt"]);
      request.cancel();
      await result;
    }
    other.cancel();
    await second;
    assert.deepEqual(service.active(), []);
  }
});

test("Save keeps byte folders distinct and starts blank for non-text basenames",
  { skip: process.platform !== "linux" }, async t => {
    const { cache, home } = await fixture(t);
    const raw = Buffer.concat([Buffer.from(home + "/"), Buffer.of(255)]);
    await mkdir(raw);
    await mkdir(join(home, "\\xFF"));
    const folder = Buffer.concat([raw, Buffer.from("/Work")]);
    await mkdir(folder);
    const file = Buffer.concat([folder, Buffer.from("/"), Buffer.of(254)]);
    await writeFile(file, "");
    const request = dialogRequest(cache, { ...save, file, folder: home }, new AbortController().signal);
    const current = await listed(request);
    assert.deepEqual([current.path, current.name], ["\0ff/Work", ""]);
    await request.confirm(current);
    assert.equal(request.get(), current);
    request.update(current, { name: "typed" });
    await request.confirm(request.get());
    assert.deepEqual(await request.result, { kind: "confirmed", target: "\0ff/Work/typed" });
    assert.equal((await readdir(folder)).length, 1);
    const incoming = dialogRequest(cache, { ...open, folder: new Uint8Array(folder) }, new AbortController().signal);
    assert.equal((await listed(incoming)).path, "\0ff/Work");
    incoming.cancel();
  });

test("a folder hint with no read permission falls back to Home and keeps the draft", async t => {
  const { cache, home } = await fixture(t);
  const folder = join(home, "Denied");
  await mkdir(folder, { mode: 0 });
  const result = await readdir(folder).catch(error => error.code);
  if (Array.isArray(result)) return t.skip("This account can list the test directory");
  assert.equal(result, "EACCES");
  const request = dialogRequest(cache, { ...save, folder }, new AbortController().signal);
  const shown = await listed(request);
  assert.deepEqual([shown.path, shown.name], ["", save.name]);
  request.cancel();
});

test("malformed paths and options are refused before a chooser visits any folder", async t => {
  const { cache, home } = await fixture(t);
  const visit = t.mock.method(cache, "subscribe");
  for (const dialog of [
    { ...open, folder: "relative" }, { ...open, file: home }, { ...open, folder: home + "/\0ff" },
    { ...save, folder: Buffer.from([47, 0]) }, { ...save, file: home + "/\ud800" },
    { ...save, name: null }, { ...save, file: 7 }, { ...save, folder: home, extra: "value" },
    { ...save, access: "read" }, { ...folder, access: "save" }, { ...several, access: "invalid" },
    { ...save, filters: [{ name: "Images", patterns: ["*.png"] }] },
  ]) {
    const request = dialogRequest(cache, dialog, new AbortController().signal);
    assert.deepEqual(await request.result, { kind: "unsupported" });
  }
  assert.equal(visit.mock.callCount(), 0);
});

const parentProof = { kind: "identified", identity: Uint8Array.of(1) };
const missing = { kind: "missing" };
const draftProof = { directory: parentProof, entries: [missing] };

async function transferChooser(t, item) {
  const { cache, home } = await fixture(t);
  await cache.preload("");
  const listing = cache.get("");
  const source = { path: "", listing, entries: listing.entries.filter(entry => entry.kind === "file") };
  const service = fileRequests({
    cache,
    requestDialog: (choice, signal, check) => dialogRequest(cache, choice, signal, undefined, {
      identify: async () => ({ directory: parentProof, entries: [item] }), check,
    }),
  });
  return { cache, service, source, home };
}

async function transferBrowsers(t, watch) {
  if (watch) mockWatch(t, watch);
  else quietWatch(t);
  const { cache, service, home } = await transferChooser(t, { kind: "identified", identity: Uint8Array.of(2) });
  const db = await LiveDb.open(":memory:");
  const windows = new FilesWindows(db);
  const panes = [];
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  t.after(async () => {
    await act(() => { for (const pane of panes) pane.tree.unmount(); });
    for (const pane of panes) pane.view.finish("ended");
    db.raw.close();
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  async function browser(change = { selected: ["photo"] }) {
    const view = windows.open();
    view.update(change);
    const pane = { view };
    const Read = ({ search }) => {
      const { state } = useWindowState();
      const { snapshot } = useFolder(state.path);
      const listing = useMemo(() => folderRows(snapshot, state.direction, search), [snapshot, state.direction, search]);
      pane.current = useTransferSelection(state, snapshot, listing, service);
      return null;
    };
    pane.show = (search = "") => act(() => {
      const child = h(FilesWindowContext.Provider, { value: view },
        h(FolderCacheContext.Provider, { value: cache }, h(Read, { search })));
      if (pane.tree) pane.tree.update(child);
      else pane.tree = create(child);
    });
    pane.choose = async (operation = "copy") => {
      await act(() => { pane.done = pane.current.start(operation); });
      const dialog = service.dialog(pane.current.status.id);
      const shown = dialog.update(await listed(dialog), { selected: ["Work"] });
      return { dialog, shown };
    };
    await pane.show();
    panes.push(pane);
    return pane;
  }
  return { browser, cache, service, home, windows };
}

test("a canceled or stale browser choice cannot be replayed against the next selection", async t => {
  const { browser, cache, service, home } = await transferBrowsers(t);
  const copy = t.mock.method(cache, "startCopies", assert.fail);
  const move = t.mock.method(cache, "startMoves", assert.fail);
  const first = await browser();
  const other = await browser();
  const old = first.current;
  await act(() => {
    first.done = old.start("copy");
    void old.start("move");
  });
  assert.deepEqual(service.active(), [first.current.status.id]);
  await act(async () => {
    service.dialog(first.current.status.id).cancel();
    await first.done;
  });
  assert.equal(first.current.status.kind, "canceled");
  await act(() => old.start("copy"));
  assert.deepEqual(service.active(), []);

  const separate = await other.choose("move");
  const { dialog: changed, shown } = await first.choose();
  await act(async () => {
    first.view.update({ selected: [] });
    first.view.update({ selected: ["photo"] });
    assert.equal(changed.get(), undefined);
    await changed.confirm(shown);
    await first.done;
  });
  assert.equal(separate.dialog.get(), separate.shown);
  assert.equal(first.current.status, undefined);
  await act(async () => {
    await writeFile(join(home, "another"), "");
    await cache.prepareForOpen("");
  });
  assert.equal(separate.dialog.get(), undefined);
  await other.done;
  assert.deepEqual(other.current.status, { kind: "staleListing" });
  assert.deepEqual(service.active(), []);
  for (const selected of [[], ["photo", "Work"], ["photo", "link"], ["photo", "gone"], ["photo", "photo"]]) {
    await act(() => first.view.update({ selected }));
    assert.equal(first.current.canTransfer, false);
  }
  await act(() => first.view.update({ selected: ["photo", "another"] }));
  await first.show("photo");
  assert.equal(first.current.canTransfer, false);
  await first.show();
  const pending = await first.choose();
  await act(() => {
    first.view.update({ path: "Work" });
    first.view.update({ path: "" });
  });
  assert.equal(pending.dialog.get(), undefined);
  await first.done;
  assert.equal(first.current.status, undefined);
  assert.equal(copy.mock.callCount() + move.mock.callCount(), 0);
  assert.deepEqual(cache.transfers.snapshot().transfers, []);
});

for (const operation of ["copy", "move"]) {
  test("a changed listing retires the browser " + operation + " until a fresh press", async t => {
    let notify;
    const { browser, cache, home, windows, service } = await transferBrowsers(t, (_path, _options, changed) => {
      notify = changed;
      return { close() {}, on() {} };
    });
    const image = join(home, "other.jpg");
    await writeFile(image, "first");
    await cache.prepareForOpen("");
    const pane = await browser();
    const start = t.mock.method(cache, operation === "copy" ? "startCopies" : "startMoves", assert.fail);
    const before = pane.current;
    const first = await pane.choose(operation);
    await act(() => windows.resize(pane.view.key, { width: 800, height: 600 }));
    assert.equal(first.dialog.get(), first.shown);
    await act(async () => {
      await writeFile(image, "second");
      notify("change", "other.jpg");
      await cache.preload("");
    });
    await pane.done;
    assert.deepEqual(pane.current.status, { kind: "staleListing" });
    assert.equal(pane.current.canTransfer, true);
    await act(() => before.start(operation));
    assert.deepEqual(service.active(), []);

    const second = await pane.choose(operation);
    await first.dialog.confirm(first.shown);
    assert.equal(second.dialog.get(), second.shown);
    const old = cache.get("").entries.find(entry => entry.name === "photo");
    await act(async () => {
      const replacement = join(home, "Work", "replacement");
      await writeFile(replacement, "replacement");
      await rename(replacement, join(home, "photo"));
      await utimes(home, 1, 1);
      await cache.prepareForOpen("");
    });
    await pane.done;
    assert.equal(cache.get("").entries.find(entry => entry.name === "photo"), old);
    assert.deepEqual(pane.current.status, { kind: "staleListing" });
    assert.deepEqual(service.active(), []);
    const third = await pane.choose(operation);
    await act(async () => {
      third.dialog.cancel();
      await pane.done;
    });
    assert.deepEqual(pane.current.status, { kind: "canceled" });
    assert.equal(start.mock.callCount(), 0);
  });
}

async function runningCopies(t, delayReceipt) {
  const { browser, cache, home } = await transferBrowsers(t);
  await writeFile(join(home, "second"), "");
  await cache.prepareForOpen("");
  const snapshot = cache.get("");
  const rows = folderRows(snapshot, "descending", "").rows.filter(row => row.kind === "file");
  assert.equal(rows.length, 2);
  const pane = await browser({ selected: [rows[1].name, rows[0].name], direction: "descending" });
  const before = pane.view.get();
  const calls = [];
  const reply = Promise.withResolvers();
  const admitted = Promise.withResolvers();
  let now = 0;
  const queue = new TransferQueue((request, options) => {
    const result = Promise.withResolvers();
    calls.push({ request, ...options, finish: result.resolve });
    return result.promise;
  }, () => now);
  // Supply the group and a controlled producer on every platform.
  // The Linux cases below also run the actual admission checks.
  const start = t.mock.method(cache, "startCopies", async (source, target, signal) => {
    assert.equal(source.listing, snapshot);
    assert.equal(signal.aborted, false);
    const group = queue.beginGroup();
    for (const { name } of source.entries) {
      group.add({ operation: "copy", source: source.path, destination: target.path, name }, {
        sourceParent: Buffer.of(1), destinationParent: target.chosenIdentity, item: Buffer.of(2),
      });
    }
    const ids = group.admit();
    admitted.resolve();
    if (delayReceipt) await reply.promise;
    return { kind: "queued", ids };
  });
  const { dialog, shown } = await pane.choose();
  await act(async () => {
    await Promise.all([dialog.confirm(shown), dialog.confirm(shown)]);
    assert.equal(dialog.get(), undefined);
    await Promise.race([admitted.promise, pane.done]);
  });
  if (delayReceipt) {
    await act(async () => {
      await writeFile(join(home, "arrival"), "");
      await cache.prepareForOpen("");
    });
    assert.equal(pane.current.status, undefined);
  }
  await act(async () => {
    reply.resolve();
    await pane.done;
  });
  assert.equal(start.mock.callCount(), 1);
  assert.equal(pane.view.get(), before);
  assert.deepEqual(calls.map(call => call.request.name), rows.map(row => row.name));
  if (delayReceipt) assert.equal(pane.current.status, undefined);
  else assert.deepEqual(pane.current.status, { kind: "queued", ids: calls.map(call => call.request.id) });
  for (const call of calls) call.onProgress({ phase: "copying", completedBytes: 0 });
  await act(() => pane.view.update({ selected: [] }));
  pane.view.finish("closed");
  now = 1000;
  for (const [i, call] of calls.entries()) {
    assert.equal(call.signal.aborted, false);
    call.onProgress({ phase: "copying", completedBytes: (i + 1) * 10 });
  }
  assert.equal(queue.snapshot().bytesPerSecond, 30);
  for (const call of calls) call.finish({ kind: "copied", completedBytes: 20, isShared: false });
}

test("the chooser keeps visible order and the queue keeps both speeds after selection and close", t => runningCopies(t, false));
test("a changed listing before the browser receives a queued answer cannot undo admission", t => runningCopies(t, true));

for (const change of ["cancel", "close", "disappear", "retry", "cancel then refresh"]) {
  test("retire a browser Move after confirmation during destination preparation: " + change, async t => {
    const { browser, cache, home } = await transferBrowsers(t);
    const pane = await browser();
    const entered = Promise.withResolvers();
    const release = Promise.withResolvers();
    const prepare = cache.prepareForOpen.bind(cache);
    t.mock.method(cache, "prepareForOpen", async path => {
      if (path !== "Work") return prepare(path);
      entered.resolve(true);
      await release.promise;
    });
    const start = t.mock.method(cache, "startMoves", assert.fail);
    const { dialog, shown } = await pane.choose("move");
    await dialog.confirm(shown);
    assert.equal(dialog.get(), undefined);
    assert.equal(await Promise.race([entered.promise, pane.done]), true);
    if (change === "close") pane.view.finish("closed");
    if (change === "cancel" || change === "cancel then refresh") pane.current.status.cancel();
    let next;
    const previous = pane.done;
    if (change === "disappear" || change === "retry" || change === "cancel then refresh") {
      await act(async () => {
        if (change === "disappear") await rm(join(home, "photo"));
        else await writeFile(join(home, "another"), "");
        await prepare("");
      });
      assert.equal(pane.current.canTransfer, change !== "disappear");
      if (change === "retry") next = await pane.choose("move");
    }
    await act(async () => {
      release.resolve();
      await previous;
    });
    if (change === "cancel") assert.equal(pane.current.status.kind, "canceled");
    if (change === "cancel then refresh") assert.equal(pane.current.status, undefined);
    if (change === "disappear") assert.deepEqual(pane.current.status, { kind: "staleListing" });
    if (next) {
      assert.equal(next.dialog.get(), next.shown);
      assert.equal(pane.current.status.kind, "choosing");
      await act(async () => {
        next.dialog.cancel();
        await pane.done;
      });
      assert.equal(pane.current.status.kind, "canceled");
    }
    assert.equal(start.mock.callCount(), 0);
    assert.deepEqual(cache.transfers.snapshot().transfers, []);
  });
}

// The chooser has finished by the time Kit reads the source entries.
// Hold that read across the last change, including a close inside admit().
for (const change of ["selection", "close", "missing", "admitted"]) {
  test("a Move from the browser at group admission: " + change, { skip: process.platform !== "linux" }, async t => {
    const { browser, cache, home } = await transferBrowsers(t);
    const bytes = Buffer.concat([Buffer.from(home + "/"), Buffer.of(255)]);
    await writeFile(bytes, "raw");
    await writeFile(join(home, "\\xFF"), "literal");
    await cache.prepareForOpen("");
    const keys = ["\0ff", "\\xFF"];
    const visible = folderRows(cache.get(""), "ascending", "").rows.map(row => row.name).filter(key => keys.includes(key));
    assert.equal(visible.length, 2);
    const pane = await browser({ selected: visible.toReversed() });
    const read = Promise.withResolvers();
    const release = Promise.withResolvers();
    const previous = globalThis.__kitHost;
    t.after(() => { globalThis.__kitHost = previous; });
    const moves = [];
    const source = native.statSync(home, { bigint: true }).ino;
    globalThis.__kitHost = {
      async identifyEntries(fd, names, lengths) {
        const folder = native.fstatSync(fd, { bigint: true }).ino === source ? 1 : 2;
        if (!lengths.length) return { kinds: [0], values: [1], identities: Buffer.of(folder) };
        read.resolve(names);
        await release.promise;
        return { kinds: [0, 0, 0], values: [1, 1, 1], identities: Buffer.of(folder, 3, 4) };
      },
      moveWithoutReplacing(from, name) {
        moves.push(Buffer.from(name));
        return { kind: "exists" };
      },
    };
    const ended = Promise.withResolvers();
    const stop = cache.transfers.subscribe(() => {
      const jobs = cache.transfers.snapshot().transfers;
      if (jobs.length) pane.view.finish("closed");
      if (jobs.length === 2 && jobs.every(job => job.result)) ended.resolve(jobs);
    });
    t.after(stop);
    const { dialog, shown } = await pane.choose("move");
    await dialog.confirm(shown);
    assert.equal(dialog.get(), undefined);
    const expected = visible.map(key => key === "\0ff" ? Buffer.of(255) : Buffer.from(key));
    assert.deepEqual(await Promise.race([read.promise, pane.done]), Buffer.concat(expected));
    assert.deepEqual(cache.transfers.snapshot().transfers, []);
    await act(async () => {
      if (change === "selection") pane.view.update({ selected: ["photo"] });
      if (change === "close") pane.view.finish("closed");
      if (change === "missing") {
        await rm(bytes);
        await utimes(home, 1, 1);
      }
      release.resolve();
      await pane.done;
    });
    if (change === "admitted") {
      assert.equal(pane.view.isOpen, false);
      const jobs = await ended.promise;
      assert.deepEqual(jobs.map(job => job.name), visible);
      assert.deepEqual(jobs.map(job => job.phase), ["conflict", "conflict"]);
      assert.deepEqual(moves.sort(Buffer.compare), expected.sort(Buffer.compare));
    } else {
      assert.deepEqual(cache.transfers.snapshot().transfers, []);
      assert.deepEqual(moves, []);
    }
  });
}

for (const operation of ["copy", "move"]) {
  test("only one accepted folder starts a " + operation + " with the original selection and identity", async t => {
    quietWatch(t);
    const item = { kind: "identified", identity: Uint8Array.of(2) };
    const { cache, service, source } = await transferChooser(t, item);
    const caller = new AbortController();
    const start = t.mock.method(cache, operation === "copy" ? "startCopies" : "startMoves",
      async () => ({ kind: "queued", ids: ["one"] }));
    const [file] = source.entries;
    const result = service.transfer({ id: "local" }, operation, source, caller.signal);
    source.entries.length = 0;
    const request = service.dialog("local");
    const shown = request.update(await listed(request), { selected: ["Work"] });
    request.subscribe(() => {
      if (!request.get()) {
        assert.equal(start.mock.callCount(), 0);
        item.identity.fill(3);
      }
    });
    await Promise.all([request.confirm(shown), request.confirm(shown)]);
    await request.confirm(shown);
    assert.equal(request.get(), undefined);
    assert.deepEqual(await result, { kind: "queued", ids: ["one"] });
    assert.equal(start.mock.callCount(), 1);
    const [original, destination, signal] = start.mock.calls[0].arguments;
    assert.equal(original.listing, source.listing);
    assert.equal(original.entries[0], file);
    assert.equal(destination.path, "Work");
    assert.equal(destination.listing, cache.get("Work"));
    assert.deepEqual(destination.chosenIdentity, Uint8Array.of(2));
    assert.equal(signal, caller.signal);
  });
}

test("a missing or unproven destination settles without offering the path alone", async t => {
  quietWatch(t);
  for (const item of [missing, { kind: "unavailable", reason: "otherMount" }, { kind: "identified", identity: new Uint8Array() }]) {
    const { cache, service, source } = await transferChooser(t, item);
    const start = t.mock.method(cache, "startCopies", assert.fail);
    const result = service.transfer({ id: "local" }, "copy", source, new AbortController().signal);
    const request = service.dialog("local");
    await request.confirm(request.update(await listed(request), { selected: ["Work"] }));
    assert.equal(request.get(), undefined);
    assert.deepEqual(await result, { kind: "unsupported" });
    assert.equal(start.mock.callCount(), 0);
  }
});

test("a reused ID and caller loss during destination preparation cannot submit a transfer", async t => {
  quietWatch(t);
  const { cache, service, source } = await transferChooser(t, parentProof);
  const start = t.mock.method(cache, "startMoves", assert.fail);
  const first = new AbortController();
  const retired = service.transfer({ id: "local" }, "move", source, first.signal);
  const previous = service.dialog("local");
  const old = previous.update(await listed(previous), { selected: ["Work"] });
  first.abort();
  const caller = new AbortController();
  const result = service.transfer({ id: "local" }, "move", source, caller.signal);
  const request = service.dialog("local");
  await previous.confirm(old);
  assert.deepEqual(await retired, { kind: "canceled" });
  assert.equal(service.dialog("local"), request);
  const shown = request.update(await listed(request), { selected: ["Work"] });
  const reading = Promise.withResolvers();
  const finish = Promise.withResolvers();
  const subscribe = cache.subscribe.bind(cache);
  let release;
  t.mock.method(cache, "subscribe", (path, notify) => {
    const stop = subscribe(path, notify);
    if (path !== "Work") return stop;
    release = t.mock.fn(stop);
    return release;
  });
  const prepare = cache.prepareForOpen.bind(cache);
  t.mock.method(cache, "prepareForOpen", async path => {
    if (path !== "Work") return prepare(path);
    reading.resolve();
    await finish.promise;
  });
  await request.confirm(shown);
  assert.equal(request.get(), undefined);
  assert.equal(await Promise.race([reading.promise, result]), undefined);
  assert.equal(release.mock.callCount(), 0);
  caller.abort();
  assert.equal(release.mock.callCount(), 1);
  finish.resolve();
  assert.deepEqual(await result, { kind: "canceled" });
  assert.equal(release.mock.callCount(), 1);
  assert.equal(start.mock.callCount(), 0);
  assert.deepEqual(service.active(), []);
});

test("Save observes a suggestion when ready, then coalesces typing and flushes before Replace", async t => {
  withoutWatch(t);
  const { cache, home } = await fixture(t);
  const first = Promise.withResolvers();
  const listedFile = { directory: parentProof, entries: [{ kind: "unavailable", reason: "otherMount" }] };
  const identify = t.mock.fn(async (handle, [name]) => {
    first.resolve(name);
    return name === "note" ? listedFile : draftProof;
  });
  const check = t.mock.fn(async () => true);
  const request = dialogRequest(cache, { ...save, file: join(home, "Work", "new"), filters },
    new AbortController().signal, async () => ({ kind: "matched", matches: { fits: () => false } }), { identify, check });
  await listed(request);
  assert.equal(await first.promise, "Draft.txt");
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const reads = t.mock.method(cache, "observeSaveName");
  for (const name of ["n", "no", "not", "note"]) {
    request.update(request.get(), { name });
    t.mock.timers.tick(80);
  }
  assert.equal(reads.mock.callCount(), 0);
  const shown = request.get();
  assert.deepEqual(shown.visible.entries, []);
  assert.equal(await request.confirm(shown, "replace"), undefined);
  assert.equal(check.mock.callCount(), 0);
  assert.equal(await request.confirm(shown), "askReplace");
  assert.equal(reads.mock.callCount(), 1);
  assert.equal(identify.mock.callCount(), 2);
  assert.equal(identify.mock.calls[1].arguments[0].fd, -1);
  assert.equal(check.mock.callCount(), 0);
  request.setFilter(shown, 1);
  assert.equal(await request.confirm(shown, "replace"), undefined);
  assert.equal(check.mock.callCount(), 0);
  const current = request.get();
  assert.equal(await request.confirm(current, "replace"), undefined);
  assert.equal(check.mock.callCount(), 0);
  assert.equal(await request.confirm(current), "askReplace");
  assert.equal(await request.confirm(current, "replace"), undefined);
  t.mock.timers.tick(1000);
  assert.equal(reads.mock.callCount(), 1);
  assert.equal(check.mock.callCount(), 1);
  assert.deepEqual(check.mock.calls[0].arguments[0], { path: "Work", names: ["note"], identities: listedFile });
  assert.equal(check.mock.calls[0].arguments[1].aborted, false);
  assert.deepEqual(await request.result, { kind: "confirmed", target: "Work/note", filter: 1 });
});

test("only the settled valid Save draft receives a read, and Open cannot observe an absent name", async t => {
  withoutWatch(t);
  const { cache } = await fixture(t);
  const identify = t.mock.fn(async () => draftProof);
  const check = t.mock.fn(async () => true);
  const request = dialogRequest(cache, { kind: "save" }, new AbortController().signal, undefined, { identify, check });
  const initial = await listed(request);
  const caller = new AbortController();
  assert.equal(await cache.observeChoice({ ...initial, selected: ["new"] }, initial.snapshot, caller.signal, identify), undefined);
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const reads = t.mock.method(cache, "observeSaveName");
  for (const name of ["", "..", "part/file", "\0ff", "é".repeat(128), "Work", "link"]) {
    request.update(request.get(), { name });
    t.mock.timers.tick(1000);
    assert.equal(await request.confirm(request.get()), undefined);
  }
  assert.equal(identify.mock.callCount(), 0);
  assert.equal(check.mock.callCount(), 0);
  assert.equal(reads.mock.callCount(), 0);
  let name = "";
  for (const letter of "project-report-final.txt") {
    name += letter;
    request.update(request.get(), { name });
    t.mock.timers.tick(80);
  }
  assert.equal(reads.mock.callCount(), 0);
  t.mock.timers.tick(300);
  assert.equal(reads.mock.callCount(), 1);
  assert.equal(await request.confirm(request.get()), undefined);
  assert.equal(identify.mock.callCount(), 1);
  assert.equal(identify.mock.calls[0].arguments[0].fd, -1);
  assert.deepEqual(check.mock.calls[0].arguments[0], { path: "", names: [name], identities: draftProof });
  assert.deepEqual(await request.result, { kind: "confirmed", target: name });
});

test("Save never infers absence or replacement from a failed or contradictory observation", async t => {
  withoutWatch(t);
  const { cache } = await fixture(t);
  const failed = { kind: "failed", code: "EACCES" };
  const unknown = { kind: "unavailable", reason: "fileSystem" };
  const check = t.mock.fn(async () => true);
  for (const [name, directory, entry] of [
    ["fresh", parentProof, parentProof], ["fresh", parentProof, failed], ["fresh", failed, missing],
    ["fresh", unknown, unknown], ["fresh", parentProof, { kind: "invalidName" }],
    ["photo", parentProof, missing], ["photo", parentProof, { kind: "invalidName" }], ["photo", failed, parentProof],
    ["photo", parentProof, undefined],
  ]) {
    const identify = t.mock.fn(async () => {
      if (!entry) throw new Error("read failed");
      return { directory, entries: [entry] };
    });
    const request = dialogRequest(cache, { kind: "save", name }, new AbortController().signal, undefined, { identify, check });
    const shown = await listed(request);
    assert.equal(await request.confirm(shown), undefined);
    assert.equal(await request.confirm(shown, "replace"), undefined);
    const retry = request.get();
    assert.deepEqual(retry, shown);
    assert.equal(request.reviewFor(shown), undefined);
    assert.equal(typeof request.reviewFor(retry), "function");
    assert.equal(await request.confirm(retry), undefined);
    assert.equal(await request.confirm(retry, "replace"), undefined);
    assert.equal(request.get(), retry);
    assert.equal(check.mock.callCount(), 0);
    assert.equal(identify.mock.callCount(), 1);
    request.cancel();
  }
});

test("Save retries a failed suggestion only on request and requires a fresh confirmation", async t => {
  withoutWatch(t);
  const { cache, home } = await fixture(t);
  const identify = t.mock.fn(async () => draftProof);
  identify.mock.mockImplementationOnce(async () => { throw new Error("read failed"); });
  const check = t.mock.fn(async () => true);
  const request = dialogRequest(cache, { ...save, folder: join(home, "Work"), filters, filter: 1 },
    new AbortController().signal, async () => ({ kind: "matched", matches: { fits: () => false } }), { identify, check });
  const first = await listed(request);
  await request.confirm(first);
  const shown = request.get();
  assert.deepEqual([shown.name, shown.path, shown.filter], [save.name, "Work", 1]);
  await request.confirm(shown);
  assert.equal(identify.mock.callCount(), 1);
  assert.equal(typeof request.reviewFor(shown), "function");
  await request.reviewFor(shown)();
  await request.confirm(shown);
  assert.equal(check.mock.callCount(), 0);
  await request.confirm(request.get());
  assert.deepEqual(await request.result, { kind: "confirmed", target: "Work/Draft.txt", filter: 1 });
  assert.equal(identify.mock.callCount(), 2);
  assert.equal(check.mock.callCount(), 1);
});

test("a refresh never substitutes new evidence for a changed Save destination", async t => {
  withoutWatch(t);
  const { cache, home } = await fixture(t);
  for (const change of ["appeared", "replaced", "parent"]) {
    const folder = join(home, change);
    await mkdir(folder);
    const target = join(folder, "draft");
    if (change !== "appeared") await writeFile(target, "old");
    await utimes(folder, 1, 1);
    const identify = t.mock.fn(async () => ({
      directory: parentProof, entries: [change === "appeared" ? missing : parentProof],
    }));
    const check = t.mock.fn(async () => false);
    const request = dialogRequest(cache, { kind: "save", folder, name: "draft" },
      new AbortController().signal, undefined, { identify, check });
    const old = await listed(request);
    assert.equal(await request.confirm(old), change === "appeared" ? undefined : "askReplace");
    const calls = change === "appeared" ? 1 : 0;
    assert.equal(check.mock.callCount(), calls);
    if (change === "parent") {
      await rename(folder, folder + "-old");
      await mkdir(folder);
    }
    if (change === "replaced") await rename(target, target + "-old");
    await writeFile(target, "new");
    await cache.prepareForOpen(change);
    const fresh = request.get();
    assert.notEqual(fresh.snapshot, old.snapshot);
    assert.equal(await request.confirm(old), undefined);
    assert.equal(await request.confirm(old, "replace"), undefined);
    assert.equal(await request.confirm(fresh), undefined);
    assert.equal(await request.confirm(fresh, "replace"), undefined);
    assert.equal(identify.mock.callCount(), 1);
    assert.equal(check.mock.callCount(), calls);
    assert.equal(request.get(), fresh);
    request.cancel();
  }
});

for (const change of ["appeared", "replaced", "same listing"]) {
  test("Kit reports a changed Save destination before the watch fires: " + change, async t => {
    quietWatch(t);
    const { cache, home } = await fixture(t);
    const name = change === "appeared" ? save.name : "photo";
    const target = join(home, name);
    const original = change === "appeared" ? missing : parentProof;
    const fresh = { kind: "identified", identity: Uint8Array.of(2) };
    let item = original;
    const identify = t.mock.fn(async () => ({ directory: parentProof, entries: [item] }));
    const match = async () => ({ kind: "matched", matches: { fits: () => false } });
    const { server, get } = fileRequestServer({
      cache,
      requestDialog: (options, signal, check) => dialogRequest(cache, options, signal, match, { identify, check }),
    });
    const changed = { kind: "changed", items: [0] };
    const pinChoice = t.mock.fn(async () => ({ kind: "pinned", choice: {} }));
    pinChoice.mock.mockImplementationOnce(async () => {
      if (change === "replaced") await rename(target, join(home, "old"));
      if (change !== "same listing") await writeFile(target, "new");
      item = fresh;
      return changed;
    });
    const caller = new AbortController();
    const result = server.choose({ ...save, name, id: "test", filters, filter: 1 },
      { signal: caller.signal, pinChoice, releaseChoice() {} });
    const [input] = await chooserWindows(get()[0]);
    input.shown();
    const { dialog } = get()[0];
    const before = await listed(dialog);
    if (change === "appeared") await input.confirm(before);
    else {
      assert.equal(await input.confirm(before), "askReplace");
      await input.confirm(before, "replace");
    }
    const current = await listed(dialog);
    assert.equal(pinChoice.mock.callCount(), 1);
    assert.equal(identify.mock.callCount(), 1);
    await input.confirm(before, change === "appeared" ? undefined : "replace");
    assert.deepEqual(pinChoice.mock.calls.map(call => call.arguments[0].items[0].identity), [original]);
    assert.deepEqual([current.path, current.name, current.filter], ["", name, 1]);
    assert(current.snapshot.entries.some(row => row.name === name));
    assert(!current.visible.entries.some(row => row.name === name));
    if (change === "same listing") assert.equal(current.snapshot, before.snapshot);
    assert.deepEqual(get()[0].check, changed);
    await input.confirm(current);
    await input.confirm(current, "replace");
    assert.equal(identify.mock.callCount(), 1);
    assert.equal(pinChoice.mock.callCount(), 1);
    await dialog.reviewFor(current)();
    const reviewed = dialog.get();
    assert.equal(get()[0].check, undefined);
    await input.confirm(reviewed, "replace");
    assert.equal(await input.confirm(reviewed), "askReplace");
    assert.equal(pinChoice.mock.callCount(), 1);
    await input.confirm(reviewed, "replace");
    assert.deepEqual(await result, { kind: "chosen", choice: {}, filter: 1 });
    assert.equal(identify.mock.callCount(), 2);
    assert.equal(pinChoice.mock.callCount(), 2);
    assert.deepEqual(pinChoice.mock.calls[1].arguments[0].items, [{ name: Buffer.from(name), identity: fresh }]);
  });
}

test("Save review of a new name can retry a failed read and never submits by itself", async t => {
  withoutWatch(t);
  const { cache, home } = await fixture(t);
  const identify = t.mock.fn(async () => draftProof);
  const check = t.mock.fn(async () => true);
  const request = dialogRequest(cache, save, new AbortController().signal, undefined, { identify, check });
  const first = await listed(request);
  assert.equal(request.reviewFor(first), undefined);
  await mkdir(join(home, "Album"));
  await cache.prepareForOpen("");
  const shown = await listed(request);
  const review = request.reviewFor(shown);
  const reads = t.mock.method(cache, "observeSaveName");
  const failed = { kind: "failed", code: "EACCES" };
  const rejected = [undefined, { directory: parentProof, entries: [failed] },
    { directory: failed, entries: [missing] }, { directory: parentProof, entries: [parentProof] }];
  for (const answer of rejected) {
    reads.mock.mockImplementationOnce(async () => answer);
    await request.reviewFor(shown)();
    assert.equal(request.get(), shown);
    assert.equal(await request.confirm(shown), undefined);
  }
  await request.reviewFor(shown)();
  const current = request.get();
  assert.notEqual(current, shown);
  assert.equal(request.reviewFor(current), undefined);
  await review();
  await request.confirm(shown);
  await request.confirm(current, "replace");
  assert.equal(check.mock.callCount(), 0);
  await request.confirm(current);
  assert.equal(reads.mock.callCount(), rejected.length + 1);
  assert.equal(check.mock.callCount(), 1);
  assert.deepEqual(check.mock.calls[0].arguments[0], { path: "", names: [save.name], identities: draftProof });
  assert.deepEqual(await request.result, { kind: "confirmed", target: save.name });
});

test("Save review uses the new parent and requires its own Replace decision", async t => {
  withoutWatch(t);
  const { cache, home } = await fixture(t);
  const folder = join(home, "Work");
  await utimes(folder, 1, 1);
  const identify = t.mock.fn(async handle => {
    const { ino } = await handle.stat();
    const item = { kind: "unavailable", reason: "otherMount" };
    return { directory: { kind: "identified", identity: Buffer.from(String(ino)) }, entries: [item] };
  });
  const check = t.mock.fn(async () => true);
  const request = dialogRequest(cache, { ...save, folder, name: "note" }, new AbortController().signal,
    undefined, { identify, check });
  const original = await listed(request);
  assert.equal(await request.confirm(original), "askReplace");
  await rename(folder, folder + "-old");
  await mkdir(folder);
  await writeFile(join(folder, "note"), "new");
  await cache.prepareForOpen("Work");
  const changed = request.get();
  await request.reviewFor(changed)();
  const reviewed = request.get();
  for (const view of [original, changed, reviewed]) await request.confirm(view, "replace");
  assert.equal(await request.confirm(reviewed), "askReplace");
  assert.equal(check.mock.callCount(), 0);
  await request.confirm(reviewed, "replace");
  assert.deepEqual(await request.result, { kind: "confirmed", target: "Work/note" });
  assert.equal(identify.mock.callCount(), 2);
  const [old, fresh] = await Promise.all(identify.mock.calls.map(call => call.result));
  assert.notDeepEqual(old.directory, fresh.directory);
  assert.equal(check.mock.calls[0].arguments[0].identities, fresh);
});

test("Save review cannot follow an edit, filter, visit, listing change or caller cancellation", async t => {
  withoutWatch(t);
  const { cache, home } = await fixture(t);
  for (const action of ["edit", "filter", "visit", "refresh", "cancel"]) {
    const caller = new AbortController();
    const started = Promise.withResolvers();
    const gate = Promise.withResolvers();
    const proof = { directory: parentProof, entries: [parentProof] };
    const identify = t.mock.fn(async () => proof);
    const check = t.mock.fn(async () => true);
    const request = dialogRequest(cache, { ...save, filters, name: "photo" }, caller.signal,
      async () => ({ kind: "matched", matches: { fits: () => false } }), { identify, check });
    assert.equal(await request.confirm(await listed(request)), "askReplace");
    await mkdir(join(home, action));
    await cache.prepareForOpen("");
    const shown = await listed(request);
    identify.mock.mockImplementationOnce(async handle => {
      started.resolve(handle);
      await gate.promise;
      return proof;
    });
    const review = request.reviewFor(shown);
    const pending = review();
    const held = await started.promise;
    await review();
    await request.confirm(shown);
    assert.equal(identify.mock.callCount(), 2);
    if (action === "edit") request.update(shown, { name: "changed" });
    if (action === "filter") request.setFilter(shown, 1);
    if (action === "visit") request.update(shown, { path: "Work" });
    if (action === "cancel") caller.abort();
    if (action === "refresh") {
      await mkdir(join(home, "new"));
      await cache.prepareForOpen("");
    }
    gate.resolve();
    await pending;
    assert.equal(held.fd, -1);
    assert.equal(check.mock.callCount(), 0);
    assert.equal(request.reviewFor(shown), undefined);
    if (action === "filter" || action === "refresh") {
      assert.equal(typeof request.reviewFor(await listed(request)), "function");
    }
    if (action === "cancel") assert.deepEqual(await request.result, { kind: "cancelled" });
    request.cancel();
  }
});

test("Replace hands the original failed or unavailable evidence to the check without a new read", async t => {
  withoutWatch(t);
  const { cache } = await fixture(t);
  const unavailable = { kind: "unavailable", reason: "fileSystem" };
  const failed = { kind: "failed", code: "EACCES" };
  for (const [directory, item] of [[parentProof, failed], [failed, failed], [unavailable, unavailable]]) {
    const identities = { directory, entries: [item] };
    const identify = t.mock.fn(async () => identities);
    const check = t.mock.fn(async () => false);
    const request = dialogRequest(cache, { kind: "save", name: "photo" }, new AbortController().signal, undefined,
      { identify, check });
    const shown = await listed(request);
    assert.equal(await request.confirm(shown), "askReplace");
    assert.equal(check.mock.callCount(), 0);
    assert.equal(await request.confirm(shown, "replace"), undefined);
    assert.equal(check.mock.calls[0].arguments[0].identities, identities);
    assert.equal(identify.mock.callCount(), 1);
    assert.equal(request.get(), shown);
    request.cancel();
  }
});

test("a pending Save observation cannot survive a new draft, a visit or cancellation", async t => {
  withoutWatch(t);
  const { cache } = await fixture(t);
  for (const action of ["edit", "visit", "cancel"]) {
    const began = Promise.withResolvers();
    const gate = Promise.withResolvers();
    const identify = t.mock.fn(async handle => {
      began.resolve(handle);
      await gate.promise;
      return { directory: parentProof, entries: [parentProof] };
    });
    const check = t.mock.fn(async () => true);
    const request = dialogRequest(cache, { kind: "save", name: "photo" }, new AbortController().signal,
      undefined, { identify, check });
    const first = await listed(request);
    const held = await began.promise;
    const pending = request.confirm(first);
    assert.equal(await request.confirm(first, "replace"), undefined);
    assert.equal(check.mock.callCount(), 0);
    if (action === "edit") {
      request.update(first, { name: "other" });
      request.update(request.get(), { name: first.name });
    } else if (action === "visit") {
      request.update(first, { path: "Work" });
    } else {
      request.cancel();
      assert.deepEqual(await request.result, { kind: "cancelled" });
    }
    gate.resolve();
    assert.equal(await pending, undefined);
    assert.equal(held.fd, -1);
    assert.equal(check.mock.callCount(), 0);
    if (action === "edit") {
      // The old read ended without evidence. The same name has a new draft.
      const current = request.get();
      assert.equal(request.reviewFor(current), undefined);
      assert.equal(await request.confirm(current), "askReplace");
      assert.equal(identify.mock.callCount(), 2);
    }
    request.cancel();
  }
});

test("an approval arriving after a file takes the checked name cannot close Save", async t => {
  withoutWatch(t);
  const { cache, home } = await fixture(t);
  await utimes(home, 1, 1);
  const checking = Promise.withResolvers();
  const gate = Promise.withResolvers();
  const identify = t.mock.fn(async () => draftProof);
  const request = dialogRequest(cache, save, new AbortController().signal, undefined, {
    identify,
    check: async (choice, signal) => {
      checking.resolve({ choice, signal });
      await gate.promise;
      return true;
    },
  });
  const shown = await listed(request);
  const attempt = request.confirm(shown);
  const { choice, signal } = await checking.promise;
  assert.equal(identify.mock.calls[0].arguments[0].fd, -1);
  assert.equal(choice.identities.entries[0].kind, "missing");
  await writeFile(join(home, save.name), "taken");
  gate.resolve();
  await attempt;
  assert.ok(signal.aborted);
  assert.ok(request.get());
  assert.notEqual(request.get().snapshot, shown.snapshot);
  assert.equal(identify.mock.callCount(), 1);
  request.cancel();
});

test("a selected directory cannot submit or replace a draft in the parent folder", async t => {
  quietWatch(t);
  const { cache } = await fixture(t);
  const identify = async () => ({ directory: parentProof, entries: [parentProof] });
  const check = t.mock.fn(async () => true);
  const request = dialogRequest(cache, { ...save, name: "photo" }, new AbortController().signal, undefined, { identify, check });
  const initial = await listed(request);
  assert.equal(await request.confirm(initial), "askReplace");
  request.update(initial, { selected: ["Work"] });
  const selected = request.get();
  assert.equal(await request.confirm(selected), undefined);
  await request.confirm(selected, "replace");
  request.update(selected, { name: "photo" });
  const typed = request.get();
  assert.deepEqual(typed.selected, []);
  await request.confirm(initial, "replace");
  await request.confirm(typed, "replace");
  assert.equal(check.mock.callCount(), 0);
  assert.equal(await request.confirm(typed), "askReplace");
  await request.confirm(typed, "replace");
  assert.equal(check.mock.callCount(), 1);
  assert.equal(request.get(), undefined);
  assert.deepEqual(await request.result, { kind: "confirmed", target: "photo" });
});

test("Save folder retires an outstanding check and blocks reentrant Save until creation settles", async t => {
  quietWatch(t);
  const { cache } = await fixture(t);
  const checking = Promise.withResolvers();
  const answer = Promise.withResolvers();
  const finish = Promise.withResolvers();
  const create = t.mock.method(cache, "createFolder", () => finish.promise);
  const check = t.mock.fn((choice, signal) => {
    checking.resolve(signal);
    return answer.promise;
  });
  const request = dialogRequest(cache, save, new AbortController().signal, undefined, {
    identify: async () => draftProof, check,
  });
  const shown = await listed(request);
  const pending = request.confirm(shown);
  const signal = await Promise.race([checking.promise, pending]);
  assert.ok(signal);
  const creating = request.createFolder(shown, "Album");
  assert.ok(signal.aborted);
  assert.equal(await request.createFolder(request.get(), "Duplicate"), false);
  answer.resolve(true);
  await pending;
  await request.confirm(request.get());
  assert.equal(check.mock.callCount(), 1);
  assert.ok(request.get());
  finish.resolve();
  assert.deepEqual(await creating, { confirmed: undefined });
  assert.equal(await request.createFolder(shown, "Stale"), false);
  request.subscribe(request.cancel);
  assert.equal(await request.createFolder(request.get(), "Canceled"), false);
  assert.deepEqual(await request.result, { kind: "cancelled" });
  assert.equal(create.mock.callCount(), 1);
});
