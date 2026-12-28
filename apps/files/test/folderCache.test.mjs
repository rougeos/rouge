import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import native from "node:fs";
import fs, { mkdir, mkdtemp, rename, rm, symlink, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { addonPath } from "@rouge-kit/react/addon";
import { folderWriter } from "./folderWriter.mjs";
import { FolderCache, VolumeFolders } from "../src/folderCache.ts";

async function fixture(t, identify, moveWithoutReplacing) {
  const build = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(build, { recursive: true });
  const root = await mkdtemp(join(build, "files-test-"));
  const cache = new FolderCache(root, identify, undefined, moveWithoutReplacing);
  t.after(async () => {
    cache.close();
    await rm(root, { recursive: true, force: true });
  });
  return { root, cache };
}

async function eventually(check, reason = "a folder change") {
  for (let i = 0; i < 200; i++) {
    if (check()) {
      return;
    }
    await delay(25);
  }
  assert.fail("Timed out waiting for " + (typeof reason === "function" ? reason() : reason));
}

test("Home and a likely child stay warm with no readers, including dot names", async t => {
  const { root, cache } = await fixture(t);
  await mkdir(join(root, ".folder"));
  await writeFile(join(root, ".name"), "");
  await symlink(".folder", join(root, "link"));
  assert.equal(cache.get(""), undefined);
  await Promise.all([cache.preload(""), cache.preload(".folder")]);
  const home = cache.get("");
  assert.deepEqual(Object.fromEntries(home.entries.map(item => [item.name, item.kind])), {
    ".folder": "directory", ".name": "file", link: "symlink",
  });
  const leave = cache.subscribe("", () => assert.fail("reader already left"));
  assert.equal(cache.get(""), home);
  assert.deepEqual(cache.get(".folder").entries, []);
  leave();
  await rename(join(root, ".name"), join(root, "new"));
  await eventually(() => cache.get("")?.entries.some(item => item.name === "new"));
  const warm = cache.get("");
  cache.subscribe("", () => {});
  assert.equal(cache.get(""), warm);
  cache.close();
  assert.equal(cache.get(""), undefined);
  assert.throws(() => cache.preload(""));
});

test("rejects absolute, noncanonical and link paths, including intermediate links", async t => {
  const { root, cache } = await fixture(t);
  for (const key of [root, "..", "a/../b", "a/./b", "a//b", "a/", "a\0b", "\ud800"]) {
    assert.throws(() => cache.preload(key));
  }
  await mkdir(join(root, "target"));
  await symlink(".", join(root, "link"));
  for (const key of ["link", "link/target"]) {
    await cache.preload(key);
    assert.match(cache.get(key).error, /^(ELOOP|ENOTDIR)$/);
  }
});

test("watches a folder through deletion and replacement", async t => {
  const { root, cache } = await fixture(t);
  await mkdir(join(root, "a"));
  cache.subscribe("a", () => {});
  await eventually(() => cache.get("a")?.entries.length === 0);
  await rename(join(root, "a"), join(root, "b"));
  await eventually(() => cache.get("a")?.error === "ENOENT");
  await mkdir(join(root, "a"));
  await writeFile(join(root, "a", "new"), "");
  await eventually(() => cache.get("a")?.entries[0]?.name === "new");
  await rm(join(root, "a", "new"));
  await eventually(() => cache.get("a")?.entries.length === 0);
});

test("a missing folder retries quietly until its error changes or it returns", async t => {
  const { root, cache } = await fixture(t);
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const seen = [];
  let next = Promise.withResolvers();
  cache.subscribe("a", () => {
    seen.push(cache.get("a"));
    next.resolve();
  });
  await next.promise;
  assert.equal(seen[0].error, "ENOENT");

  t.mock.timers.tick(2_000);
  await cache.preload("a");
  assert.equal(seen.length, 1);
  assert.equal(cache.get("a"), seen[0]);

  await writeFile(join(root, "a"), "");
  next = Promise.withResolvers();
  t.mock.timers.tick(2_000);
  await next.promise;
  assert.equal(seen[1].error, "ENOTDIR");

  await rm(join(root, "a"));
  await mkdir(join(root, "a"));
  await writeFile(join(root, "a", "new"), "");
  next = Promise.withResolvers();
  t.mock.timers.tick(2_000);
  await next.promise;
  assert.equal(seen[2].entries[0].name, "new");
});

test("a reader waiting through a retry receives the same error", async t => {
  const { cache } = await fixture(t);
  await cache.preload("missing");
  const first = cache.get("missing");
  const current = t.mock.fn();
  const waiting = t.mock.fn();
  cache.subscribe("missing", current);
  const pending = cache.preload("missing");
  assert.equal(cache.get("missing", true), first);
  assert.equal(cache.get("missing"), undefined);
  cache.subscribe("missing", waiting);
  await Promise.all([pending, cache.prepareForOpen("missing")]);
  assert.equal(cache.get("missing"), first);
  assert.equal(current.mock.callCount(), 1);
  assert.equal(waiting.mock.callCount(), 1);
});

test("a fresh visit after a folder returns rechecks an earlier missing result", async t => {
  const { root, cache } = await fixture(t);
  const missing = Promise.withResolvers();
  const release = Promise.withResolvers();
  const directory = cache.directory.bind(cache);
  t.mock.method(cache, "directory", async path => {
    try {
      return await directory(path);
    } catch (error) {
      missing.resolve(error.code);
      await release.promise;
      throw error;
    }
  });
  // A read during the gap between rename and recreation finishes late.
  const earlier = cache.preload("a");
  const pin = new AbortController();
  try {
    assert.equal(await missing.promise, "ENOENT");
    const folder = join(root, "a");
    await mkdir(folder);
    await writeFile(join(folder, "new"), "");
    const visit = cache.prepareRequest([folder], pin.signal);
    release.resolve();
    await earlier;
    assert.equal(await visit, "a");
    assert.equal(cache.get("a").entries[0].name, "new");
  } finally {
    release.resolve();
    pin.abort();
  }
});

function disableWatches(t) {
  t.mock.method(native, "watch", () => { throw new Error("watch unavailable"); });
  syncBuiltinESMExports();
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
}

// Delay the result after enumeration, keeping real directory watches active.
function interceptReads(t, read) {
  const original = fs.readdir;
  t.mock.method(fs, "readdir", async (...args) => read(await original(...args)));
  syncBuiltinESMExports();
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
}

test("window open checks for an undelivered rename without enumerating unchanged folders", async t => {
  const { root, cache } = await fixture(t);
  await writeFile(join(root, "old"), "");
  native.utimesSync(root, 1, 1);
  const watch = native.watch;
  t.mock.method(native, "watch", (path, options) => watch(path, options, () => {}));
  let reads = 0;
  interceptReads(t, items => {
    reads++;
    return items;
  });
  await cache.preload("");
  const warm = cache.get("");
  await cache.prepareForOpen("");
  assert.equal(cache.get(""), warm);
  assert.equal(reads, 1);
  native.renameSync(join(root, "old"), join(root, "new"));
  assert.equal(cache.get(""), warm);
  await cache.prepareForOpen("");
  assert.equal(cache.get("").entries[0].name, "new");
  assert.equal(reads, 2);
});

test("a mutation during a shared read supersedes that result", async t => {
  const { root, cache } = await fixture(t);
  const gate = Promise.withResolvers();
  let reads = 0;
  interceptReads(t, async items => {
    reads++;
    await gate.promise;
    return items;
  });
  const watch = t.mock.method(native, "watch");
  syncBuiltinESMExports();
  const ready = cache.preload("");
  const seen = [];
  let timeout;
  try {
    cache.subscribe("", () => seen.push(cache.get("").entries.length));
    await eventually(() => reads === 1);
    // Watch setup itself can report a change before the write on macOS.
    const watcher = watch.mock.calls.at(-1)?.result;
    assert.ok(watcher, "the shared read needs an active folder watch");
    const observed = Promise.withResolvers();
    watcher.once("change", observed.resolve);
    await writeFile(join(root, "new"), "");
    timeout = setTimeout(() => {
      observed.reject(new Error("Timed out after 3 s waiting for a folder watch event during the shared read"));
    }, 3000);
    await observed.promise;
  } finally {
    clearTimeout(timeout);
    gate.resolve();
  }
  await ready;
  assert.equal(cache.get("")?.entries[0]?.name, "new", "expected the updated listing after the watch event");
  assert.ok(!seen.includes(0), "the subscriber saw the old empty listing");
});

test("rapid hints bound concurrent reads and retention, close drops late results", async t => {
  const { root, cache } = await fixture(t);
  const keys = Array.from({ length: 40 }, (_, i) => String(i));
  await Promise.all(keys.map(key => mkdir(join(root, key))));
  await cache.preload("");
  const gate = Promise.withResolvers();
  let reads = 0;
  interceptReads(t, async items => {
    reads++;
    await gate.promise;
    return items;
  });
  const hints = Promise.all(keys.map(key => cache.preload(key)));
  await eventually(() => reads === 3);
  await delay(50);
  assert.equal(reads, 3);
  gate.resolve();
  await hints;
  assert.equal(keys.filter(key => cache.get(key)).length, 15);
  // A delayed watch event can still be refreshing Home. Its last complete
  // snapshot must survive the burst.
  assert.ok(cache.get("", true));
  await cache.preload("");
  assert.ok(cache.get(""));
  const late = cache.preload("0");
  cache.close();
  await late;
  await delay(50);
  assert.equal(cache.get("0"), undefined);
});

test("oversized folders remain complete while visible and leave the idle cache", async t => {
  const { root, cache } = await fixture(t);
  const item = { name: "item", isDirectory: () => false, isFile: () => true };
  interceptReads(t, () => Array(20_001).fill(item));
  const pin = new AbortController();
  assert.equal(await cache.prepareRequest([root], pin.signal), "");
  const home = cache.get("");
  assert.equal(home.entries.length, 20_001);
  const leave = cache.subscribe("", () => {});
  pin.abort();
  assert.equal(cache.get(""), home);
  leave();
  assert.equal(cache.get(""), undefined);
});

test("a failed watch allows reading, then resubscribing revalidates", async t => {
  const { cache, root } = await fixture(t);
  disableWatches(t);
  await cache.preload("");
  assert.deepEqual(cache.get("").entries, []);
  await writeFile(join(root, ".changed"), "");
  cache.subscribe("", () => {});
  await eventually(() => cache.get("")?.entries.length === 1);
});

for (const change of ["unchanged", "replaced", "cancelled", "closed"]) {
  test(`selection waits only for an active read without a watch: ${change}`, async t => {
    const { cache, root } = await fixture(t);
    disableWatches(t);
    await writeFile(join(root, "file"), "original");
    native.utimesSync(root, 1, 1);
    await cache.preload("");
    if (change === "replaced") {
      await rename(join(root, "file"), join(root, "before"));
      await writeFile(join(root, "file"), "replacement");
      await rm(join(root, "before"));
      native.utimesSync(root, 2, 2);
    }
    const started = Promise.withResolvers();
    const finish = Promise.withResolvers();
    let reads = 0;
    interceptReads(t, async entries => {
      reads++;
      started.resolve();
      await finish.promise;
      return entries;
    });
    cache.subscribe("", () => {});
    await started.promise;
    const controller = new AbortController();
    const directory = { kind: "identified", identity: Uint8Array.of(1) };
    const identify = t.mock.fn(async () => ({ directory, entries: [directory] }));
    const pending = cache.observeSelection({ path: "", selected: ["file"] }, controller.signal, identify);
    if (change === "cancelled") controller.abort();
    if (change === "closed") cache.close();
    finish.resolve();
    const result = await pending;
    assert.equal(reads, 1);
    assert.equal(identify.mock.callCount(), change === "unchanged" ? 1 : 0);
    assert.deepEqual(result?.items, change === "unchanged" ? [directory.identity] : undefined);
  });
}

test("sequential hints keep independent watches when Linux reuses directory descriptors", async t => {
  const { root, cache } = await fixture(t);
  const keys = Array.from({ length: 8 }, (_, i) => "dir" + i);
  const watched = [];
  const watch = native.watch;
  t.mock.method(native, "watch", (path, ...args) => {
    watched.push(path);
    return watch(path, ...args);
  });
  syncBuiltinESMExports();
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
  for (const key of keys) {
    await mkdir(join(root, key));
    await cache.preload(key);
    const leave = cache.subscribe(key, () => {});
    leave();
  }
  if (process.platform === "linux") {
    assert.ok(new Set(watched).size < keys.length);
  }
  await Promise.all(keys.map(key => writeFile(join(root, key, key), "")));
  await eventually(() => keys.every(key => cache.get(key)?.entries[0]?.name === key));
});

test("moving a watched parent invalidates its child without a watch on Home", async t => {
  const { root, cache } = await fixture(t);
  await mkdir(join(root, "parent/child"), { recursive: true });
  await writeFile(join(root, "parent/child/old"), "");
  await cache.preload("parent");
  await cache.preload("parent/child");
  cache.subscribe("parent/child", () => {});
  await rename(join(root, "parent"), join(root, "moved"));
  await eventually(() => cache.get("parent/child")?.error === "ENOENT");
  await mkdir(join(root, "parent/child"), { recursive: true });
  await writeFile(join(root, "parent/child/new"), "");
  await eventually(() => cache.get("parent/child")?.entries[0]?.name === "new");
});

test("a restored deep listing follows an unwatched ancestor's replacement", async t => {
  const { root, cache } = await fixture(t);
  const path = "a/b/c";
  await mkdir(join(root, path), { recursive: true });
  await writeFile(join(root, path, "old"), "");
  await cache.preload("");
  cache.subscribe(path, () => {});
  await cache.preload(path);
  assert.equal(cache.get(path).entries[0].name, "old");
  await rename(join(root, "a/b"), join(root, "a/away"));
  await mkdir(join(root, path), { recursive: true });
  await writeFile(join(root, path, "new"), "");
  await eventually(() => cache.get(path)?.entries[0]?.name === "new");
});

test("a new reader cannot take a known stale snapshot during a refresh", async t => {
  const { root, cache } = await fixture(t);
  const gate = Promise.withResolvers();
  let hold = false;
  let waiting = false;
  interceptReads(t, async items => {
    if (hold) {
      waiting = true;
      await gate.promise;
    }
    return items;
  });
  await cache.preload("");
  assert.deepEqual(cache.get("").entries, []);
  hold = true;
  await writeFile(join(root, "added"), "");
  try {
    await eventually(() => waiting);
    assert.equal(cache.get(""), undefined);
    assert.deepEqual(cache.get("", true).entries, []);
    cache.subscribe("", () => {});
    assert.equal(cache.get(""), undefined);
  } finally {
    gate.resolve();
  }
  await cache.preload("");
  assert.equal(cache.get("").entries[0].name, "added");
});

test("unchanged rows retain identity across a refresh", async t => {
  const { root, cache } = await fixture(t);
  await writeFile(join(root, "stable"), "");
  t.mock.method(native, "watch", () => { throw new Error("force revalidation"); });
  syncBuiltinESMExports();
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
  await cache.preload("");
  const first = cache.get("");
  let notifications = 0;
  cache.subscribe("", () => notifications++);
  await cache.preload("");
  assert.equal(cache.get(""), first);
  assert.equal(notifications, 0);
  const pending = cache.preload("");
  assert.equal(cache.get(""), undefined);
  assert.equal(cache.get("", true), first);
  await pending;
  assert.equal(cache.get(""), first);
  assert.equal(notifications, 1);
  await writeFile(join(root, "before"), "");
  await cache.preload("");
  assert.equal(cache.get("").entries.find(item => item.name === "stable"), first.entries[0]);
  assert.equal(notifications, 2);
});

test("byte labels preserve readable spans and distinguish literal escapes", async () => {
  const { byteNames } = await import("../src/byteNames.ts");
  const rows = byteNames([
    { name: Buffer.from("雪�") },
    { name: Buffer.concat([Buffer.from("雪�"), Buffer.from([0xf0, 0x9f]), Buffer.from(".txt")]) },
    { name: Buffer.from("\\xFF\\xFF") },
    { name: Buffer.from([0xff, 0xff]) },
    { name: Buffer.concat([Buffer.from("\\xFF"), Buffer.from([0xff])]) },
  ]);
  assert.equal(rows[0].label, "雪�");
  assert.equal(rows[1].label, "雪�\\xF0\\x9F.txt");
  assert.equal(rows[2].label, "\\xFF\\xFF");
  assert.equal(new Set(rows.map(row => row.label)).size, rows.length);
  assert.equal(new Set(rows.map(row => row.name)).size, rows.length);
});

test("a folder request accepts one existing Home folder and never follows a link", async t => {
  const { root, cache } = await fixture(t);
  const child = join(root, "drafts", ".hidden");
  await mkdir(child, { recursive: true });
  await writeFile(join(child, "note"), "");
  await symlink("drafts", join(root, "alias"));
  const request = async paths => {
    const pin = new AbortController();
    try {
      return await cache.prepareRequest(paths, pin.signal);
    } finally {
      pin.abort();
    }
  };
  assert.equal(await request([root]), "");
  assert.equal(await request([root + "/"]), "");
  assert.equal(await request([root + "//./drafts/.hidden/"]), "drafts/.hidden");
  assert.equal(cache.get("drafts/.hidden").entries[0].name, "note");
  for (const paths of [
    [], [root, child], [child, child], [""], ["drafts"], [root + "-other"], [root + "/.."],
    [child + "/.."], [root + "/alias/../drafts"], [root + "/alias"], [root + "/alias/.hidden"],
    [child + "/note"], [child + "/missing"], [root + "/\0ff"], [root + "/\ud800"],
  ]) {
    assert.equal(await request(paths), undefined, JSON.stringify(paths));
  }
  assert.equal(await request([new Uint8Array(Buffer.from(child))]), "drafts/.hidden");
  for (const path of [root + "-other", child + "/..", root + "/alias", child + "/note", child + "/missing", root + "/\0ff"]) {
    assert.equal(await request([Buffer.from(path)]), undefined);
  }
  const bytes = Buffer.from(child);
  for (const paths of [null, bytes, [bytes, child], [null], [{}], [[...bytes]], [Uint16Array.from(bytes)]]) {
    assert.equal(await request(paths), undefined);
  }
  // The warm entry must not authorize a later request through a new link.
  native.renameSync(join(root, "drafts"), join(root, "moved"));
  native.symlinkSync("moved", join(root, "drafts"));
  assert.equal(await request([child]), undefined);
});

test("a late requested listing cannot replace a newer visit or survive quit", async t => {
  const { root, cache } = await fixture(t);
  await mkdir(join(root, "old"));
  await writeFile(join(root, "old", "held"), "");
  const gate = Promise.withResolvers();
  const started = Promise.withResolvers();
  interceptReads(t, async items => {
    if (items[0]?.name === "held") {
      started.resolve();
      await gate.promise;
    }
    return items;
  });
  const old = new AbortController();
  const pending = cache.prepareRequest([join(root, "old")], old.signal);
  try {
    await started.promise;
    old.abort();
    const current = new AbortController();
    assert.equal(await cache.prepareRequest([root], current.signal), "");
    current.abort();
  } finally {
    gate.resolve();
  }
  assert.equal(await pending, undefined);
  const last = cache.prepareRequest([root], new AbortController().signal);
  cache.close();
  assert.equal(await last, undefined);
});

test("an unreadable request is refused even when the directory exists", async t => {
  const { root, cache } = await fixture(t);
  await mkdir(join(root, "unreadable"));
  interceptReads(t, () => { throw Object.assign(new Error(), { code: "EACCES" }); });
  const pin = new AbortController();
  assert.equal(await cache.prepareRequest([join(root, "unreadable")], pin.signal), undefined);
  assert.equal(cache.get("unreadable").error, "EACCES");
});

const linux = { skip: process.platform !== "linux" };

function detailReads(t, read) {
  const original = fs.lstat;
  t.mock.method(fs, "lstat", async (path, options) => {
    const info = await original(path, options);
    return Buffer.isBuffer(path) ? read(path, info) : info;
  });
  syncBuiltinESMExports();
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
}

function holdDetailRead(t) {
  const gate = Promise.withResolvers();
  const started = Promise.withResolvers();
  detailReads(t, async (_, info) => {
    started.resolve();
    await gate.promise;
    return info;
  });
  return { gate, started };
}

test("entry details only read requested names and distinguish zero, unavailable, directory and link", async t => {
  disableWatches(t);
  const { root, cache } = await fixture(t);
  await writeFile(join(root, "empty"), "");
  await writeFile(join(root, "hidden"), "unknown");
  await writeFile(join(root, "other"), "not requested");
  await mkdir(join(root, "folder"));
  await symlink("other", join(root, "link"));
  const reads = [];
  detailReads(t, (path, info) => {
    const name = path.toString().split("/").at(-1);
    reads.push(name);
    if (name === "hidden") throw Object.assign(new Error(), { code: "EACCES" });
    return info;
  });
  await cache.preload("");
  const shown = cache.get("");
  assert.deepEqual(reads, []);
  const answers = new Map();
  const empty = shown.entries.find(entry => entry.name === "empty");
  cache.observeDetails("", shown, { ...empty }, info => answers.set("forged", info));
  for (const entry of shown.entries.filter(item => item.name !== "other")) {
    cache.observeDetails("", shown, entry, info => answers.set(entry.name, info));
  }
  const other = [];
  const leave = cache.observeDetails("", shown, empty, info => other.push(info));
  await eventually(() => answers.size === 5 && other.length);
  leave();
  assert.deepEqual(reads.sort(), ["empty", "folder", "hidden", "link"]);
  assert.equal(answers.get("forged"), undefined);
  assert.equal(answers.get("hidden"), undefined);
  assert.equal(answers.get("empty").size, 0n);
  assert.equal(other[0], answers.get("empty"));
  for (const name of ["empty", "folder", "link"]) {
    const info = await fs.lstat(join(root, name), { bigint: true });
    assert.equal(answers.get(name).mtimeNs, info.mtimeNs);
    if (name !== "empty") assert.equal(answers.get(name).size, undefined);
  }
});

test("entry details follow edits on the same listing and discard an earlier read after leaving", async t => {
  const { root, cache } = await fixture(t);
  const path = join(root, "note.txt");
  await writeFile(path, "old");
  const { gate, started } = holdDetailRead(t);
  await cache.preload("");
  const shown = cache.get("");
  const seen = [];
  const left = [];
  const leave = cache.observeDetails("", shown, shown.entries[0], info => left.push(info));
  cache.observeDetails("", shown, shown.entries[0], info => seen.push(info));
  try {
    await started.promise;
    leave();
    left.length = 0;
    // The watcher can already have invalidated the pending read before
    // started resolves. Keep that signal and require the edited value below.
    await writeFile(path, "edited");
    let state = "no reader notification";
    await eventually(() => {
      if (!seen.length) return false;
      if (seen.at(-1)) {
        state = "value instead of invalidation";
        return false;
      }
      const listing = cache.get("");
      if (listing === shown) return true;
      state = listing === undefined ? "listing unavailable after invalidation" : "listing replaced after invalidation";
      return false;
    }, () => "detail invalidation on the same listing while the old read is pending (" + state + ")");
  } finally {
    gate.resolve();
  }
  await eventually(() => seen.at(-1)?.size === 6n, "the edited size after releasing the old read");
  assert.ok(!seen.some(value => value?.size === 3n));
  assert.deepEqual(left, []);
  await fs.utimes(path, 5, 5);
  await eventually(() => seen.at(-1)?.mtimeNs === 5_000_000_000n, "the new modification time after utimes");
  assert.equal(cache.get(""), shown);
});

test("an edit queued on the current watch survives a sibling refresh", async t => {
  const { root, cache } = await fixture(t);
  const path = join(root, "note.txt");
  await writeFile(path, "old");
  await writeFile(join(root, "other"), "");
  let watcher;
  t.mock.method(native, "watch", (_path, _options, notify) => {
    const events = new EventEmitter().on("change", notify);
    events.close = () => events.removeAllListeners();
    watcher = events;
    return events;
  });
  const { gate, started } = holdDetailRead(t);
  await cache.preload("");
  const shown = cache.get("");
  const seen = [];
  cache.observeDetails("", shown, shown.entries.find(row => row.name === "note.txt"), info => seen.push(info));
  try {
    await started.promise;
    const original = watcher;
    original.emit("change", "change", "other");
    // The edit happens during refresh, but the notification arrives after
    // enumeration. A closed watcher loses the queued event.
    native.writeFileSync(path, "edited");
    await cache.preload("");
    original.emit("change", "change", "note.txt");
    assert.deepEqual(seen, [undefined]);
  } finally {
    gate.resolve();
  }
  await eventually(() => seen.at(-1)?.size === 6n, "the edited size after a sibling refresh");
  assert.ok(!seen.some(value => value?.size === 3n));

  // No name could mean the watched directory itself moved.
  const previous = watcher;
  previous.emit("change", "rename", null);
  await cache.preload("");
  assert.notEqual(watcher, previous);
  assert.equal(previous.listenerCount("change"), 0);
});

for (const delivery of ["real watch", "fresh visit before the watch"]) {
  test(`entry details retire on same-name replacement with a ${delivery}`, async t => {
    const { root, cache } = await fixture(t);
    if (delivery !== "real watch") {
      const watch = native.watch;
      t.mock.method(native, "watch", (path, options) => watch(path, options, () => {}));
      syncBuiltinESMExports();
      t.after(() => {
        t.mock.restoreAll();
        syncBuiltinESMExports();
      });
    }
    await mkdir(join(root, "work"));
    const path = join(root, "work/note");
    await writeFile(path, "first");
    await writeFile(join(root, "replacement"), "next");
    await fs.utimes(join(root, "work"), 1, 1);
    await cache.preload("work");
    const before = cache.get("work");
    const first = [];
    const leave = cache.observeDetails("work", before, before.entries[0], info => first.push(info));
    await eventually(() => first.at(-1)?.size === 5n);
    await rename(join(root, "replacement"), path);
    if (delivery !== "real watch") await cache.prepareForOpen("work");
    await eventually(() => cache.get("work") && cache.get("work") !== before);
    const after = cache.get("work");
    assert.equal(after.entries[0], before.entries[0]);
    assert.equal(first.at(-1), undefined);
    const next = [];
    cache.observeDetails("work", after, after.entries[0], info => next.push(info));
    leave();
    await eventually(() => next.at(-1)?.size === 4n);
    assert.ok(!first.some(value => value?.size === 4n));
  });
}

test("entry details use exact Linux bytes even beside the literal escape", linux, async t => {
  disableWatches(t);
  const { root, cache } = await fixture(t);
  await writeFile(Buffer.concat([Buffer.from(root + "/"), Buffer.from([255])]), "raw");
  await writeFile(join(root, "\\xFF"), "text");
  await cache.preload("");
  const shown = cache.get("");
  const sizes = new Map();
  for (const entry of shown.entries) {
    cache.observeDetails("", shown, entry, info => sizes.set(entry.name, info?.size));
  }
  await eventually(() => sizes.size === 2);
  assert.deepEqual(sizes, new Map([["\0ff", 3n], ["\\xFF", 4n]]));
});

test("entry details check the parent again when a watch misses a replacement", async t => {
  disableWatches(t);
  const { root, cache } = await fixture(t);
  await mkdir(join(root, "work"));
  await writeFile(join(root, "work/note"), "old");
  const { gate, started } = holdDetailRead(t);
  await cache.preload("work");
  const shown = cache.get("work");
  const seen = [];
  cache.observeDetails("work", shown, shown.entries[0], info => seen.push(info));
  try {
    await started.promise;
    await rename(join(root, "work"), join(root, "away"));
    await mkdir(join(root, "work"));
    await writeFile(join(root, "work/note"), "next");
  } finally {
    gate.resolve();
  }
  await eventually(() => seen.length);
  assert.deepEqual(seen, [undefined]);
});

test("entry details keep one outstanding lookup across disjoint readers", async t => {
  disableWatches(t);
  const { root, cache } = await fixture(t);
  for (let i = 0; i < 12; i++) {
    await writeFile(join(root, String(i)), "x".repeat(i));
  }
  await cache.preload("");
  const shown = cache.get("");
  const opened = t.mock.method(fs, "open");
  const { gate, started } = holdDetailRead(t);
  const retired = [];
  const current = [];
  let pending;
  try {
    for (const entry of shown.entries) {
      const leave = cache.observeDetails("", shown, entry, info => retired.push(info));
      if (entry === shown.entries[0]) {
        await started.promise;
      }
      await new Promise(resolve => setImmediate(resolve));
      leave();
    }
    cache.observeDetails("", shown, shown.entries.at(-1), info => current.push(info?.size));
    await new Promise(resolve => setImmediate(resolve));
    pending = opened.mock.callCount();
  } finally {
    gate.resolve();
  }
  await eventually(() => current.length);
  assert.deepEqual(retired, []);
  assert.deepEqual(current, [BigInt(shown.entries.at(-1).name)]);
  assert.equal(pending, 1);
  // One retired pin, then the active pin and its final path check.
  assert.equal(opened.mock.callCount(), 3);
});

test("entry details let a fresh reader replace one leaving mid-read", async t => {
  disableWatches(t);
  const { root, cache } = await fixture(t);
  const file = join(root, "note");
  await writeFile(file, "one");
  const { gate, started } = holdDetailRead(t);
  await cache.preload("");
  const shown = cache.get("");
  const entry = shown.entries[0];
  const remaining = [];
  const joined = [];
  const leave = cache.observeDetails("", shown, entry, () => assert.fail("retired reader"));
  cache.observeDetails("", shown, entry, info => remaining.push(info?.size));
  try {
    await started.promise;
    leave();
    await writeFile(file, "revised");
    cache.observeDetails("", shown, entry, info => joined.push(info?.size));
  } finally {
    gate.resolve();
  }
  await eventually(() => joined.length);
  assert.deepEqual(remaining, [7n]);
  assert.deepEqual(joined, [7n]);
});

test("creation requires one literal name and a current listing", async t => {
  const { root, cache } = await fixture(t);
  await mkdir(join(root, "current"));
  await cache.preload("current");
  const listing = cache.get("current");
  for (const name of ["", ".", "..", "../escape", "nested/child", "/absolute", "a\0b", "\0ff", "\ud800"]) {
    await assert.rejects(cache.createFolder("current", name), { code: "EINVAL" });
  }
  if (process.platform === "linux") {
    for (const path of ["", root, "..", "current/..", "current/.", "current/", "\0ff2f"]) {
      await assert.rejects(cache.createFolder(path, "new"), { code: "ESTALE" });
    }
  } else {
    await assert.rejects(cache.createFolder("current", "new"), { code: "ENOTSUP" });
  }
  assert.equal(cache.get("current"), listing);
  assert.deepEqual(await fs.readdir(join(root, "current")), []);
  assert.deepEqual(await fs.readdir(root), ["current"]);
});

test("creation refreshes a byte-named parent without a watch and preserves exact text", linux, async t => {
  const { root, cache } = await fixture(t);
  folderWriter(t, cache);
  const raw = Buffer.concat([Buffer.from(root + "/"), Buffer.from([0xff])]);
  await mkdir(raw);
  await mkdir(join(root, "\\xFF"));
  await mkdir(join(root, "�"));
  disableWatches(t);
  const seen = [];
  const key = "\0ff";
  cache.subscribe(key, () => seen.push(cache.get(key).entries));
  await cache.preload(key);
  const name = ".🗃️ draft ";
  await cache.createFolder(key, name);
  assert.deepEqual(seen, [[], [{ name, kind: "directory" }]]);
  assert.deepEqual(await fs.readdir(raw), [name]);
  assert.deepEqual(await fs.readdir(join(root, "\\xFF")), []);
  assert.deepEqual(await fs.readdir(join(root, "�")), []);
});

test("creation never replaces a file, directory, dangling link or a late arrival", linux, async t => {
  const { root, cache } = await fixture(t);
  folderWriter(t, cache);
  await mkdir(join(root, "directory"));
  await writeFile(join(root, "file"), "keep");
  await symlink("missing", join(root, "link"));
  await cache.preload("");
  const before = cache.get("");
  for (const name of ["file", "directory", "link"]) {
    await assert.rejects(cache.createFolder("", name), { code: "EEXIST" });
    assert.equal(cache.get(""), before);
  }
  assert.equal(await fs.readFile(join(root, "file"), "utf8"), "keep");
  assert.equal(await fs.readlink(join(root, "link")), "missing");
  assert.deepEqual(await fs.readdir(root), ["directory", "file", "link"]);

  const create = fs.mkdir;
  t.mock.method(fs, "mkdir", async (...args) => {
    await writeFile(join(root, "late"), "won", { flag: "wx" });
    return create(...args);
  });
  syncBuiltinESMExports();
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
  await assert.rejects(cache.createFolder("", "late"), { code: "EEXIST" });
  assert.equal(await fs.readFile(join(root, "late"), "utf8"), "won");
});

test("Save creates once without selecting when folder proof is unavailable", linux, async t => {
  const { root, cache } = await fixture(t);
  disableWatches(t);
  const work = join(root, "Work");
  await mkdir(work);
  await cache.preload("Work");
  const { createFolder } = folderWriter(t, cache, {
    made: { kind: "unproven" }, unsupported: { kind: "unsupported" },
  });
  assert.equal(await cache.createFolder("Work", "made"), undefined);
  assert.equal(await cache.createFolder("Work", "unsupported"), undefined);
  assert.deepEqual((await fs.readdir(work)).sort(), ["made", "unsupported"]);

  // A pre-write refusal cannot authorize a plain mkdir in a moved parent.
  const moved = join(root, "Moved");
  createFolder.mock.mockImplementationOnce(async () => {
    await rename(work, moved);
    await mkdir(work);
    return { kind: "unsupported" };
  });
  await assert.rejects(cache.createFolder("Work", "late"), { code: "ESTALE" });
  assert.equal(createFolder.mock.callCount(), 3);
  assert.deepEqual(await fs.readdir(work), []);
  assert.deepEqual((await fs.readdir(moved)).sort(), ["made", "unsupported"]);
});

test("a missing parent, a replacement and an intermediate link cannot receive a write", linux, async t => {
  const { root, cache } = await fixture(t);
  await mkdir(join(root, "parent/current"), { recursive: true });
  const watch = native.watch;
  t.mock.method(native, "watch", (path, options) => watch(path, options, () => {}));
  syncBuiltinESMExports();
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
  const path = "parent/current";
  await cache.preload(path);
  const before = cache.get(path);
  await rename(join(root, "parent"), join(root, "moved"));
  await assert.rejects(cache.createFolder(path, "new"), { code: "ENOENT" });
  await symlink("moved", join(root, "parent"));
  await assert.rejects(cache.createFolder(path, "new"), { code: /^(ELOOP|ENOTDIR)$/ });
  await fs.unlink(join(root, "parent"));
  await mkdir(join(root, path), { recursive: true });
  await assert.rejects(cache.createFolder(path, "new"), { code: "ESTALE" });
  assert.deepEqual(await fs.readdir(join(root, path)), []);
  assert.deepEqual(await fs.readdir(join(root, "moved/current")), []);
  assert.equal(cache.get(path), before);
});

const identified = { kind: "identified", identity: Uint8Array.of(5) };
const identify = async (_directory, names) => ({ directory: identified, entries: names.map(() => identified) });
const prepare = (cache, path, key) => cache.prepareRename(path, key, cache.get(path), new AbortController().signal);

test("rename only sends a listed source and a literal target under the same parent", async t => {
  const { root, cache } = await fixture(t, identify, () => assert.fail("unexpected rename"));
  const path = "parent";
  await mkdir(join(root, path));
  await writeFile(join(root, path, "old"), "");
  await assert.rejects(prepare(cache, path, "old"), { code: "ESTALE" });
  disableWatches(t);
  await cache.preload(path);
  const before = cache.get(path);
  const submit = await prepare(cache, path, "old");
  for (const name of ["", ".", "..", "nested/new", "\0ff", "bad\0name", "\ud800"]) {
    await assert.rejects(submit(name), { code: "EINVAL" });
  }
  for (const source of ["unlisted", "../old", "\0ff", "old\0name"]) {
    await assert.rejects(prepare(cache, path, source), { code: "ESTALE" });
  }
  await rename(join(root, path), join(root, "moved"));
  await symlink("moved", join(root, path));
  await assert.rejects(submit("new"), { code: "ESTALE" });
  await fs.unlink(join(root, path));
  await mkdir(join(root, path));
  await writeFile(join(root, path, "old"), "another item");
  await assert.rejects(prepare(cache, path, "old"), { code: "ESTALE" });
  assert.equal(cache.get(path), before);
});

test("a rename cannot acquire a replacement during capture or work without identity", async t => {
  const unavailable = { kind: "unavailable", reason: "fileSystem" };
  const proof = { directory: identified, entries: [unavailable] };
  const { root, cache } = await fixture(t, async () => proof, () => assert.fail("unexpected move"));
  disableWatches(t);
  await writeFile(join(root, "note"), "original");
  await cache.preload("");
  await assert.rejects(prepare(cache, "", "note"), { code: "ENOTSUP" });
  proof.directory = unavailable;
  proof.entries = [identified];
  await assert.rejects(prepare(cache, "", "note"), { code: "ENOTSUP" });
  proof.directory = identified;
  const shown = cache.get("");
  await rename(join(root, "note"), join(root, "old"));
  await writeFile(join(root, "note"), "replacement");
  await assert.rejects(prepare(cache, "", "note"), { code: "ESTALE" });
  await cache.prepareForOpen("");
  await assert.rejects(cache.prepareRename("", "note", shown, new AbortController().signal), { code: "ESTALE" });
});

test("rename forwards exact source bytes and reports each Kit refusal without retrying", linux, async t => {
  let outcome;
  let calls = 0;
  let directory;
  const target = ".📚 notes ";
  const { root, cache } = await fixture(t, identify, async (source, targetEntry, { item }) => {
    const { directory: handle, name: from } = source;
    const to = targetEntry.name;
    assert.equal(targetEntry.directory, handle);
    assert.deepEqual(item, identified.identity);
    calls++;
    directory = handle;
    assert.equal((await handle.stat()).ino, (await fs.stat(join(root, "items"))).ino);
    assert.deepEqual(from, Buffer.from([0xff]));
    assert.equal(to, target);
    return outcome;
  });
  const path = "items";
  await mkdir(join(root, path));
  const raw = Buffer.concat([Buffer.from(join(root, path) + "/"), Buffer.from([0xff])]);
  await writeFile(raw, "original");
  await writeFile(join(root, path, "\\xFF"), "literal");
  await writeFile(join(root, path, target), "existing");
  await cache.preload(path);
  const before = cache.get(path);
  const results = [
    [{ kind: "exists" }, "EEXIST"],
    [{ kind: "missing" }, "ENOENT"],
    [{ kind: "unsupported" }, "ENOTSUP"],
    [{ kind: "invalidName", name: "to" }, "EINVAL"],
    [{ kind: "failed", code: "EROFS" }, "EROFS"],
  ];
  for (const [result, code] of results) {
    outcome = result;
    const submit = await prepare(cache, path, "\0ff");
    await assert.rejects(submit(target), { code });
    assert.equal(directory.fd, -1);
    assert.equal(cache.get(path), before);
  }
  assert.equal(calls, results.length);
  assert.equal(await fs.readFile(raw, "utf8"), "original");
  assert.equal(await fs.readFile(join(root, path, "\\xFF"), "utf8"), "literal");
  assert.equal(await fs.readFile(join(root, path, target), "utf8"), "existing");
});

test("a Kit success publishes the refreshed listing before returning, without a watch", async t => {
  // Supply both sides of the Kit contract. No ordinary rename stands in for
  // the native no-replace operation, whose atomicity needs the actual module.
  let hasRenamed = false;
  const { root, cache } = await fixture(t, identify, async ({ directory, name }, to) => {
    assert.equal(name.toString(), "old");
    assert.equal(to.name, "new");
    assert.equal((await directory.stat()).ino, (await fs.stat(root)).ino);
    assert.equal(cache.get("").entries[0].name, "old");
    hasRenamed = true;
    return { kind: "moved" };
  });
  // Expose one of two generated subtrees at a time, switching from
  // old/nested to new/nested only when the simulated operation succeeds.
  for (const name of ["old", "new"]) {
    await mkdir(join(root, name, "nested"), { recursive: true });
    await writeFile(join(root, name, "nested", name + ".txt"), "");
  }
  t.mock.method(native, "watch", () => { throw new Error("no watch"); });
  interceptReads(t, items => {
    const visible = hasRenamed ? "new" : "old";
    if (items[0].isDirectory()) {
      return items.filter(item => item.name === visible);
    }
    if (items[0].name !== visible + ".txt") {
      throw Object.assign(new Error(), { code: "ENOENT" });
    }
    return items;
  });
  const seen = [];
  cache.subscribe("", () => seen.push(cache.get("").entries[0].name));
  await cache.preload("");
  await Promise.all([cache.preload("old/nested"), cache.preload("new/nested")]);
  assert.equal(cache.get("old/nested").entries[0].name, "old.txt");
  assert.equal(cache.get("new/nested").error, "ENOENT");
  assert.equal(await (await prepare(cache, "", "old"))("new"), "confirmed");
  assert.deepEqual(seen, ["old", "new"]);
  assert.deepEqual(cache.get("").entries, [{ name: "new", kind: "directory" }]);
  await eventually(() => cache.get("old/nested")?.error === "ENOENT");
  await eventually(() => cache.get("new/nested")?.entries[0]?.name === "new.txt");
});

test("a transfer catches a replacement before any directory watch fires", linux, async t => {
  const { root, cache } = await fixture(t);
  disableWatches(t);
  await writeFile(join(root, "note"), "first");
  await writeFile(join(root, "new"), "second");
  await cache.preload("");
  const listing = cache.get("");
  const entry = listing.entries.find(item => item.name === "note");
  const previous = globalThis.__kitHost;
  t.after(() => { globalThis.__kitHost = previous; });
  let reads = 0;
  globalThis.__kitHost = {
    async identifyEntries() {
      reads++;
      await delay(20);
      await rename(join(root, "new"), join(root, "note"));
      return { kinds: [0, 0], values: [1, 1], identities: Buffer.of(7, 8) };
    },
  };
  const view = { path: "", listing };
  const result = await cache.startTransfer("copy", { ...view, entry }, view, new AbortController().signal);
  assert.equal(reads, 1);
  assert.equal(cache.get(""), listing);
  assert.deepEqual(result, { kind: "staleListing" });
  assert.deepEqual(cache.transfers.snapshot().transfers, []);
});

test("a move hands Kit both listed folders and the exact key, preserving every refusal", linux, async t => {
  let result;
  const move = t.mock.fn(async (from, to) => {
    assert.equal((await from.directory.stat()).ino, (await fs.stat(join(root, "work"))).ino);
    assert.equal((await to.directory.stat()).ino, (await fs.stat(join(root, "archive"))).ino);
    assert.deepEqual(from.name, Buffer.from([255]));
    assert.deepEqual(to.name, from.name);
    return result;
  });
  const { root, cache } = await fixture(t, undefined, move);
  disableWatches(t);
  const raw = folder => Buffer.concat([Buffer.from(join(root, folder) + "/"), Buffer.from([255])]);
  for (const folder of ["work", "archive"]) {
    await mkdir(join(root, folder));
    await writeFile(join(root, folder, "\\xFF"), "literal");
  }
  await writeFile(raw("work"), "original");
  await Promise.all([cache.preload("work"), cache.preload("archive")]);
  // A competing writer arrives after the destination listing was read.
  await writeFile(raw("archive"), "winner");
  const refusals = [
    { kind: "exists" }, { kind: "otherVolume" }, { kind: "unsupported" }, { kind: "missing" },
    { kind: "failed", code: "EROFS" }, { kind: "invalidName", name: "to" },
  ];
  for (result of refusals) {
    assert.deepEqual(await cache.move("work", "\0ff", "archive"), result);
    for (const entry of move.mock.calls.at(-1).arguments) {
      assert.equal(entry.directory.fd, -1);
    }
  }
  assert.equal(move.mock.callCount(), refusals.length);
  assert.equal(await fs.readFile(raw("work"), "utf8"), "original");
  assert.equal(await fs.readFile(raw("archive"), "utf8"), "winner");
  assert.equal(await fs.readFile(join(root, "archive", "\\xFF"), "utf8"), "literal");
});

test("a move refuses a missing, replaced or linked parent and a changed source", linux, async t => {
  const move = t.mock.fn(assert.fail);
  const { root, cache } = await fixture(t, undefined, move);
  disableWatches(t);
  for (const folder of ["work", "next/dest", "other/dest"]) {
    await mkdir(join(root, folder), { recursive: true });
  }
  await writeFile(join(root, "work", "note"), "source");
  await Promise.all([cache.preload("work"), cache.preload("next/dest"), cache.preload("other/dest")]);
  const attempt = () => cache.move("work", "note", "next/dest");
  assert.deepEqual(await cache.move("work", "..", "next/dest"), { kind: "missing" });
  await assert.rejects(cache.move("work", "note", "../other"), { code: "ESTALE" });
  await rename(join(root, "next"), join(root, "away"));
  await assert.rejects(attempt(), { code: "ENOENT" });
  await symlink("other", join(root, "next"));
  await assert.rejects(attempt(), error => ["ENOTDIR", "ELOOP"].includes(error.code));
  await rm(join(root, "next"));
  await mkdir(join(root, "next/dest"), { recursive: true });
  await assert.rejects(attempt(), { code: "ESTALE" });
  await rename(join(root, "work", "note"), join(root, "work", "earlier"));
  await writeFile(join(root, "work", "note"), "replacement");
  await assert.rejects(cache.move("work", "note", "other/dest"), { code: "ESTALE" });
  assert.equal(move.mock.callCount(), 0);
  assert.equal(await fs.readFile(join(root, "work", "earlier"), "utf8"), "source");
  assert.equal(await fs.readFile(join(root, "work", "note"), "utf8"), "replacement");
  assert.deepEqual(await fs.readdir(join(root, "other/dest")), []);
});

test("moving a folder into itself reports Kit's refusal without touching its contents", linux, async t => {
  const move = t.mock.fn(async () => ({ kind: "intoItself" }));
  const { root, cache } = await fixture(t, undefined, move);
  disableWatches(t);
  await mkdir(join(root, "folder/child"), { recursive: true });
  await writeFile(join(root, "folder/child/file"), "keep");
  await Promise.all([cache.preload(""), cache.preload("folder/child")]);
  assert.deepEqual(await cache.move("", "folder", "folder/child"), { kind: "intoItself" });
  assert.equal(move.mock.callCount(), 1);
  assert.equal(await fs.readFile(join(root, "folder/child/file"), "utf8"), "keep");
});

test("a successful move refreshes both listings and cached descendants without watches", linux, t => refreshMove(t, false));
test("a queued move refreshes both listings and cached descendants without watches", linux, t => refreshMove(t, true));

async function refreshMove(t, isQueued) {
  // Simulate the two states of the directory reader. No ordinary rename
  // stands in for the exclusive move, which requires the actual module.
  let moved = false;
  const { root, cache } = await fixture(t, undefined, async (from, to) => {
    assert.equal(from.name, "folder");
    assert.equal(to.name, "folder");
    moved = true;
    return { kind: "moved" };
  });
  disableWatches(t);
  for (const parent of ["left", "right"]) {
    await mkdir(join(root, parent, "folder/deep"), { recursive: true });
    await writeFile(join(root, parent, "folder/deep", parent + ".txt"), "");
    await writeFile(join(root, parent, parent), "");
  }
  const reads = Promise.withResolvers();
  interceptReads(t, async items => {
    if (isQueued && moved) await reads.promise;
    const visible = moved ? "right" : "left";
    if (items.some(item => item.name === "folder")) {
      return items.some(item => item.name === visible) ? items : items.filter(item => item.name !== "folder");
    }
    if (items[0].name !== visible + ".txt") {
      throw Object.assign(new Error(), { code: "ENOENT" });
    }
    return items;
  });
  const seen = { left: [], right: [] };
  for (const parent of ["left", "right"]) {
    cache.subscribe(parent, () => seen[parent].push(cache.get(parent).entries.some(item => item.name === "folder")));
    await cache.preload(parent);
    await cache.preload(parent + "/folder/deep");
  }
  assert.equal(cache.get("left/folder/deep").entries[0].name, "left.txt");
  assert.equal(cache.get("right/folder/deep").error, "ENOENT");
  if (isQueued) {
    const previous = globalThis.__kitHost;
    t.after(() => { globalThis.__kitHost = previous; });
    const identity = Buffer.of(7);
    globalThis.__kitHost = {
      identifyEntries: () => ({ kinds: [0, 0], values: [1, 1], identities: Buffer.of(7, 8) }),
      moveWithoutReplacing() {
        moved = true;
        return { kind: "moved" };
      },
    };
    const queue = cache.transfers;
    queue.enqueue({ operation: "move", source: "left", destination: "right", name: "folder" },
      { sourceParent: identity, destinationParent: identity, item: identity });
    try {
      await eventually(() => queue.snapshot().transfers[0].result);
      assert.deepEqual(queue.snapshot().transfers[0].result, { kind: "moved", destinationStatus: "changed" });
      // A new reader cannot see the old listings while the refresh is pending.
      assert.equal(cache.get("left"), undefined);
      assert.equal(cache.get("right"), undefined);
    } finally {
      reads.resolve();
    }
    await eventually(() => seen.left.length === 2 && seen.right.length === 2);
  } else {
    assert.deepEqual(await cache.move("left", "folder", "right"), { kind: "moved" });
  }
  assert.deepEqual(seen, { left: [true, false], right: [false, true] });
  await eventually(() => cache.get("left/folder/deep")?.error === "ENOENT");
  await eventually(() => cache.get("right/folder/deep")?.entries[0]?.name === "right.txt");
}

// A source-only checkout can exercise the cache without building Kit. On
// Linux in CI a missing or old native module must fail the operation checks.
let nativeFiles = linux;
if (!linux.skip && !process.env.CI) {
  try {
    addonPath();
  } catch {
    nativeFiles = { skip: "needs the Kit native module" };
  }
}

test("a volume already closing between open and subscribe never starts a read", async t => {
  const close = t.mock.fn(async () => {});
  const use = t.mock.fn();
  const cache = new VolumeFolders({ opening: 71, folder: { close, use }, untilClosing: () => AbortSignal.abort() });
  cache.subscribe("", () => assert.fail("retired"))();
  await cache.preload("child");
  await cache.prepareForOpen("");
  assert.equal(cache.get("", true), undefined);
  assert.equal(cache.close(), cache.close());
  await cache.close();
  assert.equal(close.mock.callCount(), 1);
  assert.equal(use.mock.callCount(), 0);
});

// Real Kit openFolder and Folder.use on the disk service stand-in's own
// disposable directories. No mount or system disk service is needed.
async function volumes(t) {
  const { startFakeDisks } = await import("@rouge-kit/system/testing");
  const fake = await startFakeDisks();
  const readers = [];
  t.after(async () => {
    await Promise.all(readers.map(reader => reader.close()));
    await fake.stop();
  });
  const open = async (attachment = fake.plugIn({ name: "Drive", volumes: [{ name: "Archive" }] })) => {
    const opened = await fake.disks.open(attachment + "-p1");
    assert.equal(opened.kind, "opened");
    const reader = new VolumeFolders(opened);
    readers.push(reader);
    return { reader, opened, attachment };
  };
  return { fake, open };
}

test("an opened volume lists and watches byte paths and sorts from that opening only", nativeFiles, async t => {
  const { root } = await fixture(t);
  const { open } = await volumes(t);
  const { reader, opened, attachment } = await open();
  assert.equal(reader.volumeOpening, opened.opening);
  for (const method of ["readThumbnail", "transfers", "move", "rename", "folderBytes"]) {
    assert.equal(method in reader, false);
  }
  for (const path of [root, "..", "a/../b", "./a", "a//b", "a/", "a\0b", "\0ff2f"]) {
    assert.throws(() => reader.preload(path));
  }
  const child = directory => Buffer.concat([Buffer.from(directory + "/album/"), Buffer.from([0xff])]);
  await opened.folder.use(async directory => {
    await mkdir(join(directory, "album"));
    await mkdir(join(directory, "album", "\\xFF"));
    await mkdir(child(directory));
    await writeFile(Buffer.concat([child(directory), Buffer.from([47, 0xfe])]), "bytes");
    await symlink(root, join(directory, "link"));
  });
  await reader.prepareForOpen("");
  assert.equal(reader.get("").entries.find(item => item.name === "album").kind, "directory");
  assert.equal(reader.get("").entries.find(item => item.name === "link").kind, "symlink");
  await reader.preload("link");
  assert.equal(reader.get("link").error, "EXDEV");
  await reader.preload("album");
  assert.deepEqual(reader.get("album").entries.map(item => item.name).sort(), ["\0ff", "\\xFF"]);
  const path = "album/\0ff";
  const leave = reader.subscribe(path, () => {});
  await reader.preload(path);
  const listing = reader.get(path);
  assert.equal(listing.entries[0].name, "\0fe");
  const stop = reader.subscribeSort(path, listing, () => {});
  await eventually(() => reader.sortReading(path, listing) instanceof Map);
  assert.equal(reader.sortReading(path, listing).get("\0fe").size, 5n);
  stop();
  const other = await open(attachment);
  await other.reader.preload(path);
  assert.notEqual(other.reader.get(path), listing);
  await other.reader.close();
  assert.equal(other.opened.folder.fd, -1);
  assert.equal(reader.get(path), listing);
  await opened.folder.use(directory => writeFile(Buffer.concat([child(directory), Buffer.from("/new")]), ""));
  await eventually(() => reader.get(path)?.entries.some(item => item.name === "new"));
  leave();
});

test("an unplug withdraws every view and watch during a detail read, leaving other roots live", nativeFiles, async t => {
  const { cache } = await fixture(t);
  const { fake, open } = await volumes(t);
  const { reader, opened, attachment } = await open();
  const other = await open();
  await Promise.all([cache.preload(""), other.reader.preload("")]);
  const home = cache.get("");
  const second = other.reader.get("");
  await opened.folder.use(async directory => {
    await mkdir(join(directory, "child"));
    await writeFile(join(directory, "child", "name"), "contents");
  });
  const watches = new Set();
  const watch = native.watch;
  t.mock.method(native, "watch", (...args) => {
    const watcher = watch(...args);
    watches.add(watcher);
    watcher.once("close", () => watches.delete(watcher));
    return watcher;
  });
  const { gate, started } = holdDetailRead(t);
  await Promise.all([reader.preload(""), reader.preload("child")]);
  assert.equal(watches.size, 2);
  const listing = reader.get("child");
  const seen = [];
  reader.subscribe("", () => { throw new Error("view already gone"); });
  reader.subscribe("", () => seen.push(reader.get("", true)));
  reader.subscribe("child", () => seen.push(reader.get("child", true)));
  const received = t.mock.fn();
  reader.observeDetails("child", listing, listing.entries[0], received);
  reader.subscribeSort("child", listing, () => { throw new Error("sort view gone"); });
  let closed = false;
  try {
    await started.promise;
    fake.unplug(attachment);
    await eventually(() => opened.folder.fd === -1 && !watches.size);
    assert.deepEqual(seen, [undefined, undefined]);
    assert.equal(reader.sortReading("child", listing), "stopped");
    void reader.close().then(() => { closed = true; });
    await delay(0);
    assert.equal(closed, false);
    assert.equal(cache.get(""), home);
    assert.equal(other.reader.get(""), second);
  } finally {
    gate.resolve();
    await reader.close();
  }
  assert.equal(received.mock.callCount(), 0);
  assert.equal(reader.get("child"), undefined);
});

test("explicit close settles visits before a late child listing and drains its handle", nativeFiles, async t => {
  const { open } = await volumes(t);
  const { opened, reader, attachment } = await open();
  await opened.folder.use(directory => mkdir(join(directory, "child")));
  const other = await open(attachment);
  const gate = Promise.withResolvers();
  const started = Promise.withResolvers();
  let reads = 0;
  interceptReads(t, async entries => {
    if (++reads === 1) {
      started.resolve();
      await gate.promise;
    }
    return entries;
  });
  const visit = reader.prepareForOpen("child");
  try {
    await started.promise;
    const closed = reader.close();
    assert.equal(closed, reader.close());
    await visit;
    assert.equal(reader.get("child"), undefined);
    assert.equal(opened.folder.fd, -1);
    // This second view closes while openFolder is still acquiring the child.
    const early = other.reader.preload("child");
    await other.reader.close();
    await early;
    assert.equal(reads, 1);
    assert.equal(other.reader.get("child"), undefined);
  } finally {
    gate.resolve();
    await reader.close();
  }
  assert.equal(reader.get("child"), undefined);
});

test("Kit renames the byte-named file and its folder, publishing each change without a watch", nativeFiles, async t => {
  const { root, cache } = await fixture(t);
  disableWatches(t);
  const old = join(root, "old");
  await mkdir(old);
  await writeFile(Buffer.concat([Buffer.from(old + "/"), Buffer.from([0xff])]), "original");
  await writeFile(join(old, "\\xFF"), "literal");
  await Promise.all([cache.preload(""), cache.preload("old"), cache.preload("new")]);
  assert.equal(cache.get("new").error, "ENOENT");
  assert.equal(await (await prepare(cache, "old", "\0ff"))("é.txt"), "confirmed");
  assert.deepEqual(cache.get("old").entries.map(entry => entry.name).sort(), ["\\xFF", "é.txt"]);
  assert.equal(await (await prepare(cache, "", "old"))("new"), "confirmed");
  assert.deepEqual(cache.get("").entries, [{ name: "new", kind: "directory" }]);
  await eventually(() => cache.get("old")?.error === "ENOENT");
  await eventually(() => cache.get("new")?.entries.length === 2);
  assert.equal(await fs.readFile(join(root, "new", "é.txt"), "utf8"), "original");
  assert.equal(await fs.readFile(join(root, "new", "\\xFF"), "utf8"), "literal");
});

test("Kit preserves an empty folder and a file claimed after the listing", nativeFiles, async t => {
  const { root, cache } = await fixture(t);
  disableWatches(t);
  await mkdir(join(root, "directory"));
  await writeFile(join(root, "directory", "inner"), "nested");
  await writeFile(join(root, "mine"), "original");
  await cache.preload("");
  const before = cache.get("");
  const directory = await prepare(cache, "", "directory");
  const mine = await prepare(cache, "", "mine");
  await mkdir(join(root, "empty"));
  await writeFile(join(root, "theirs"), "late", { flag: "wx" });
  await assert.rejects(directory("empty"), { code: "EEXIST" });
  await assert.rejects(mine("theirs"), { code: "EEXIST" });
  assert.equal(cache.get(""), before);
  assert.deepEqual(await fs.readdir(join(root, "empty")), []);
  assert.equal(await fs.readFile(join(root, "directory", "inner"), "utf8"), "nested");
  assert.equal(await fs.readFile(join(root, "mine"), "utf8"), "original");
  assert.equal(await fs.readFile(join(root, "theirs"), "utf8"), "late");
});

test("only one of a Kit rename and a competing exclusive create can claim a filename", nativeFiles, async t => {
  const { root, cache } = await fixture(t);
  disableWatches(t);
  const source = join(root, "source");
  const target = join(root, "target");
  await writeFile(source, "mine");
  await cache.preload("");
  const before = cache.get("");
  const submit = await prepare(cache, "", "source");
  const [move, create] = await Promise.allSettled([
    submit("target"),
    writeFile(target, "theirs", { flag: "wx" }),
  ]);
  if (move.status === "fulfilled") {
    assert.equal(create.status, "rejected");
    assert.equal(create.reason.code, "EEXIST");
    assert.equal(await fs.readFile(target, "utf8"), "mine");
    await assert.rejects(fs.stat(source), { code: "ENOENT" });
    assert.deepEqual(cache.get("").entries, [{ name: "target", kind: "file" }]);
  } else {
    assert.equal(move.reason.code, "EEXIST");
    assert.equal(create.status, "fulfilled");
    assert.equal(await fs.readFile(source, "utf8"), "mine");
    assert.equal(await fs.readFile(target, "utf8"), "theirs");
    assert.equal(cache.get(""), before);
  }
});

test("Kit moves byte and literal names separately, including a folder and its contents", nativeFiles, async t => {
  const { root, cache } = await fixture(t);
  disableWatches(t);
  const raw = parent => Buffer.concat([Buffer.from(join(root, parent) + "/"), Buffer.from([255])]);
  await mkdir(join(root, "work/\\xFF/deep"), { recursive: true });
  await mkdir(join(root, "archive"));
  await writeFile(raw("work"), "byte");
  await writeFile(join(root, "work/\\xFF/deep/notes"), "literal");
  const old = "work/\\xFF/deep";
  const next = "archive/\\xFF/deep";
  await Promise.all(["work", "archive", old, next].map(folder => cache.preload(folder)));
  assert.equal(cache.get(next).error, "ENOENT");
  assert.deepEqual(await cache.move("work", "\0ff", "archive"), { kind: "moved" });
  assert.deepEqual(cache.get("archive").entries.map(entry => entry.name), ["\0ff"]);
  assert.deepEqual(cache.get("work").entries, [{ name: "\\xFF", kind: "directory" }]);
  assert.equal(await fs.readFile(raw("archive"), "utf8"), "byte");
  await assert.rejects(fs.stat(raw("work")), { code: "ENOENT" });
  assert.deepEqual(await cache.move("work", "\\xFF", old), { kind: "intoItself" });
  assert.deepEqual(await cache.move("work", "\\xFF", "archive"), { kind: "moved" });
  assert.deepEqual(cache.get("work").entries, []);
  assert.deepEqual(cache.get("archive").entries.map(entry => entry.name).sort(), ["\0ff", "\\xFF"]);
  await eventually(() => cache.get(old)?.error === "ENOENT");
  await eventually(() => cache.get(next)?.entries[0]?.name === "notes");
  assert.equal(await fs.readFile(join(root, next, "notes"), "utf8"), "literal");
});

test("a competing item at the move destination leaves both originals in place", nativeFiles, async t => {
  const { root, cache } = await fixture(t);
  disableWatches(t);
  await mkdir(join(root, "archive"));
  await writeFile(join(root, "notes"), "mine");
  await Promise.all([cache.preload(""), cache.preload("archive")]);
  await writeFile(join(root, "archive/notes"), "theirs", { flag: "wx" });
  assert.deepEqual(await cache.move("", "notes", "archive"), { kind: "exists" });
  assert.equal(await fs.readFile(join(root, "notes"), "utf8"), "mine");
  assert.equal(await fs.readFile(join(root, "archive/notes"), "utf8"), "theirs");
});
