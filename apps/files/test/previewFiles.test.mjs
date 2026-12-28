// The watch is driven here so a change can land on either side of an open.
// CI always exercises Kit. Without the module a stand-in opens generated files only.
import assert from "node:assert/strict";
import fs from "node:fs";
import { mkdir, mkdtemp, open, rename, rm, utimes, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { openRegularFile } from "@rouge-kit/fs";
import { loadHost } from "@rouge-kit/react/platform";
import { folderRows } from "../src/folderRows.ts";
import { FolderCache } from "../src/folderCache.ts";

let native = !!process.env.CI;
if (!native) {
  try {
    native = !!loadHost().openRegularFile;
  } catch {
    // No module in this checkout.
  }
}

const root = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));
const photo = "Photo.JPG";
const pdf = "Proof.pdf";

async function fixture(t) {
  await mkdir(root, { recursive: true });
  const home = await mkdtemp(join(root, "preview-"));
  const path = "Pictures";
  const dir = join(home, path);
  await mkdir(dir);
  for (const name of [photo, pdf, "note"]) await writeFile(join(dir, name), name);
  let event;
  t.mock.method(fs, "watch", (_, options, notify) => {
    event = notify;
    return { close() {}, on() {} };
  });
  syncBuiltinESMExports();
  const files = [];
  const signal = new AbortController().signal;
  const setup = { dir, files, signal };
  const cache = new FolderCache(home, undefined, async (parent, name) => {
    let result;
    if (native) {
      result = await openRegularFile(parent, name);
    } else {
      const file = await open(join(process.platform === "linux" ? `/proc/self/fd/${parent.fd}` : dir, name), "r");
      result = { kind: "opened", file, facts: await file.stat({ bigint: true }) };
    }
    if (result.kind === "opened") {
      files.push(result.file);
      await setup.onOpened?.(parent);
    }
    return result;
  });
  t.after(async () => {
    cache.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
    await rm(home, { recursive: true, force: true });
    for (const file of files) assert.equal(file.fd, -1);
  });
  await cache.preload(path);
  const entry = (name = photo) => cache.get(path, true).entries.find(item => item.name === name);
  const refresh = async name => {
    event("rename", name);
    await cache.preload(path);
  };
  return Object.assign(setup, { cache, path, entry, refresh });
}

test("Quick Look owns its own file while a cancelled thumbnail is still reading", async t => {
  const { cache, path, entry, signal } = await fixture(t);
  const cancel = new AbortController();
  const started = Promise.withResolvers();
  const done = Promise.withResolvers();
  const job = cache.readThumbnail(path, entry(), cancel.signal, async file => {
    started.resolve(file);
    await done.promise;
    return 1;
  });
  const borrowed = await Promise.race([started.promise, job]);
  cancel.abort();
  const shown = await cache.openForQuickLook(path, entry(), signal);
  assert.notEqual(borrowed.fd, shown.fd);
  done.resolve();
  await assert.rejects(job, { name: "AbortError" });
  assert.equal(borrowed.fd, -1);
  assert.equal(fs.readFileSync(shown.fd, "utf8"), photo);
  await shown.close();
});

test("rename before its event rechecks only the selected file, then retains its row", async t => {
  const { cache, path, dir, files, entry, refresh, signal } = await fixture(t);
  const selected = entry();
  await rename(join(dir, "note"), join(dir, "other"));
  await utimes(dir, 1, 1);
  const shown = await cache.openForQuickLook(path, selected, signal);
  assert.equal(files.length, 2);
  assert.equal(files[1].fd, -1);
  await shown.close();
  const stale = await cache.readThumbnail(path, selected, signal, () => assert.fail("stale listing"));
  assert.equal(stale.kind, "staleListing");
  await refresh("other");
  assert.equal(entry(), selected);
  assert.equal(await cache.readThumbnail(path, selected, signal, async () => 42), 42);
});

test("a pending refresh can keep the snapshot without stranding a thumbnail or Quick Look", async t => {
  const { cache, path, entry, refresh, signal } = await fixture(t);
  const selected = entry();
  const busy = refresh("note");
  const read = cache.openForQuickLook(path, selected, signal);
  const stale = await cache.readThumbnail(path, selected, signal, () => assert.fail("in flight"));
  assert.equal(stale.kind, "staleListing");
  assert.equal(await stale.sameListing, true);
  await busy;
  await (await read).close();
  assert.equal(entry(), selected);
});

test("aborted thumbnail retries settle while a shared refresh is still reading", async t => {
  const { cache, path, entry, refresh, signal, files } = await fixture(t);
  const selected = entry();
  const started = Promise.withResolvers();
  const release = Promise.withResolvers();
  const read = fs.promises.readdir;
  t.mock.method(fs.promises, "readdir", async (...args) => {
    const entries = await read(...args);
    started.resolve();
    await release.promise;
    return entries;
  });
  syncBuiltinESMExports();

  const busy = refresh("note");
  const leaving = Array.from({ length: 24 }, () => new AbortController());
  const replies = [];
  const settled = [];
  try {
    await started.promise;
    const readers = [...leaving.map(cancel => cancel.signal), signal];
    for (const [index, reader] of readers.entries()) {
      const stale = await cache.readThumbnail(path, selected, reader, () => assert.fail("decode during refresh"));
      assert.equal(stale.kind, "staleListing");
      settled.push(stale.sameListing.then(same => { replies[index] = same; }));
    }
    for (const cancel of leaving) cancel.abort();
    await new Promise(resolve => setImmediate(resolve));
    assert.deepEqual(replies, leaving.map(() => false));
    assert.equal(files.length, 0);
  } finally {
    release.resolve();
    await busy;
  }
  await Promise.all(settled);
  assert.deepEqual(replies, [...leaving.map(() => false), true]);
  assert.equal(entry(), selected);
  assert.equal(await cache.readThumbnail(path, selected, signal, async () => 42), 42);
});

test("a known same-name replacement or ambiguous change retires the affected rows", async t => {
  const { cache, path, dir, entry, refresh, signal } = await fixture(t);
  const old = entry(), proof = entry(pdf), note = entry("note");
  await writeFile(join(dir, "new"), "new");
  await rename(join(dir, "new"), join(dir, photo));
  const busy = refresh("note");
  const stale = await cache.readThumbnail(path, old, signal, () => assert.fail("decode during refresh"));
  await refresh(photo);
  await busy;
  assert.equal(await stale.sameListing, false);
  assert.notEqual(entry(), old);
  assert.equal(entry(pdf), proof);
  await assert.rejects(cache.openForQuickLook(path, old, signal), { code: "ESTALE" });
  await assert.rejects(cache.openForQuickLook(path, { ...entry() }, signal), { code: "ESTALE" });
  const next = entry();
  await refresh(null);
  assert.notEqual(entry(), next);
  assert.notEqual(entry(pdf), proof);
  assert.equal(entry("note"), note);
});

for (const change of ["cancel", "replace file", "replace folder", "close parent fails"]) {
  test(`late open returns no handle after ${change}`, async t => {
    const f = await fixture(t);
    const cancel = new AbortController();
    f.onOpened = async parent => {
      f.onOpened = undefined;
      if (change === "cancel") return cancel.abort();
      if (change === "close parent fails") {
        const close = parent.close.bind(parent);
        parent.close = async () => { await close(); throw new Error("failed close"); };
        return;
      }
      if (change === "replace folder") {
        await rename(f.dir, f.dir + "-old");
        await utimes(f.dir + "-old", 1, 1);
        await mkdir(f.dir);
      }
      await writeFile(join(f.dir, "new"), "replacement");
      await rename(join(f.dir, "new"), join(f.dir, photo));
      await utimes(f.dir, 1, 1);
    };
    await assert.rejects(f.cache.openForQuickLook(f.path, f.entry(), cancel.signal));
    assert.equal(f.files.length, change === "replace file" ? 2 : 1);
  });
}

test("a thumbnail loses its row if that PDF changes during the read", async t => {
  const { cache, path, entry, refresh, signal } = await fixture(t);
  const proof = entry(pdf);
  await assert.rejects(cache.readThumbnail(path, proof, signal, async () => {
    await refresh(pdf);
    return 1;
  }), { code: "ESTALE" });
  assert.notEqual(entry(pdf), proof);
});

test("Quick Look discards an open after the cache closes", async t => {
  const f = await fixture(t);
  f.onOpened = () => f.cache.close();
  await assert.rejects(f.cache.openForQuickLook(f.path, f.entry(), f.signal), { code: "ESTALE" });
});

test("a missing file gives Quick Look a failure without a handle", async t => {
  const f = await fixture(t);
  const selected = f.entry();
  await rm(join(f.dir, photo));
  await assert.rejects(f.cache.openForQuickLook(f.path, selected, f.signal), { code: "ENOENT" });
  assert.equal(f.files.length, 0);
});

test("an unreported edit cannot publish a thumbnail of the old file", async t => {
  const { cache, path, dir, entry, signal } = await fixture(t);
  await assert.rejects(cache.readThumbnail(path, entry(), signal, async () => {
    await writeFile(join(dir, photo), "changed length");
    return 1;
  }), { code: "ESTALE" });
});

test("Kit opens exact byte names inside a byte-named folder, never a link at the same name", {
  skip: process.platform !== "linux" ? "Linux byte names" : !native && "needs Kit openRegularFile",
}, async t => {
  await mkdir(root, { recursive: true });
  const home = await mkdtemp(join(root, "preview-"));
  const cache = new FolderCache(home);
  t.after(async () => {
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  const dir = Buffer.concat([Buffer.from(home + "/"), Buffer.of(255)]);
  const raw = Buffer.concat([dir, Buffer.of(47, 254), Buffer.from(".jpg")]);
  const other = Buffer.concat([dir, Buffer.from("/\\xFE.jpg")]);
  await mkdir(dir);
  await writeFile(raw, "exact");
  await writeFile(other, "lookalike");
  await cache.preload("");
  const path = cache.get("").entries[0].name;
  await cache.preload(path);
  const entry = cache.get(path).entries.find(row => row.name.startsWith("\0"));
  const signal = new AbortController().signal;
  const file = await cache.openForQuickLook(path, entry, signal);
  assert.equal(fs.readFileSync(file.fd, "utf8"), "exact");
  await file.close();
  await rm(raw);
  fs.symlinkSync(other, raw);
  await assert.rejects(cache.openForQuickLook(path, entry, signal));
});

const identified = identity => ({ kind: "identified", identity });

test("selection evidence uses only exact listed names and never opens the selected files", async t => {
  const { cache, path, signal, files } = await fixture(t);
  const selected = [pdf, "missing", photo];
  const parent = Uint8Array.of(3);
  const items = [Uint8Array.of(2), Uint8Array.of(4)];
  let borrowed;
  const proof = await cache.observeSelection({ path, selected }, signal, async (handle, names) => {
    assert.deepEqual(names, [pdf, photo]);
    borrowed = handle;
    assert.equal((await handle.stat()).isDirectory(), true);
    return { directory: identified(parent), entries: items.map(identified) };
  });
  assert.deepEqual(proof, { parent, items: [items[0], undefined, items[1]] });
  assert.equal(borrowed.fd, -1);
  assert.equal(files.length, 0);
});

test("an unproven folder or a response of the wrong length cannot identify any selection", async t => {
  const { cache, path, signal } = await fixture(t);
  const state = { path, selected: [pdf] };
  const valid = identified(Uint8Array.of(1));
  for (const directory of [
    { kind: "failed", code: "EACCES" }, { kind: "unavailable", reason: "fileSystem" }, identified(new Uint8Array()),
  ]) {
    assert.equal(await cache.observeSelection(state, signal, async () => ({ directory, entries: [valid] })), undefined);
  }
  for (const entries of [[], [valid, valid]]) {
    assert.equal(await cache.observeSelection(state, signal, async () => ({ directory: valid, entries })), undefined);
  }
});

test("a missing or unproven entry does not shift identities onto another name", async t => {
  const { cache, path, signal } = await fixture(t);
  const selected = [pdf, "gone", "note", photo];
  const parent = Uint8Array.of(1);
  const same = Uint8Array.of(0, 255, 1);
  for (const unknown of [
    { kind: "missing" }, { kind: "unavailable", reason: "otherMount" },
    { kind: "invalidName" }, { kind: "failed", code: "EIO" },
  ]) {
    const result = await cache.observeSelection({ path, selected }, signal, async (_, names) => {
      assert.deepEqual(names, [pdf, "note", photo]);
      return { directory: identified(parent), entries: [identified(same), unknown, identified(same)] };
    });
    assert.deepEqual(result, { parent, items: [same, undefined, undefined, same] });
  }
});

test("repeated identity checks do not scan or reorder the prepared listing", async t => {
  const { cache, path, signal } = await fixture(t);
  const listing = cache.get(path);
  const previous = folderRows(listing, "descending", "");
  const entries = listing.entries;
  let reads = 0;
  Object.defineProperty(listing, "entries", { get() { reads++; return entries; } });
  for (const name of [pdf, photo, pdf]) {
    const identify = t.mock.fn(async () => ({
      directory: identified(Uint8Array.of(1)), entries: [{ kind: "missing" }],
    }));
    await cache.observeSelection({ path, selected: [name] }, signal, identify);
    assert.deepEqual(identify.mock.calls[0].arguments[1], [name]);
  }
  assert.equal(reads, 0);
  assert.equal(folderRows(listing, "descending", ""), previous);
});

test("a replacement before identity capture invalidates the listing even before a watch event", async t => {
  const { cache, path, signal, dir } = await fixture(t);
  await rename(join(dir, photo), join(dir, "elsewhere"));
  await writeFile(join(dir, photo), "replacement");
  await utimes(dir, 1, 1);
  const identify = t.mock.fn();
  assert.equal(await cache.observeSelection({ path, selected: [photo] }, signal, identify), undefined);
  assert.equal(identify.mock.callCount(), 0);
});

for (const change of ["same name", "parent", "cancel", "close"]) {
  test(`a change during identity capture drops the result and closes the directory: ${change}`, async t => {
    const { cache, path, dir, files } = await fixture(t);
    const cancel = new AbortController();
    let borrowed;
    const result = await cache.observeSelection({ path, selected: [pdf] }, cancel.signal, async handle => {
      borrowed = handle;
      if (change === "parent") {
        await rename(dir, dir + "-old");
        await mkdir(dir);
        await writeFile(join(dir, pdf), "new");
      } else if (change === "same name") {
        await rename(join(dir, pdf), join(dir, "elsewhere"));
        await writeFile(join(dir, pdf), "new");
        await utimes(dir, 1, 1);
      } else if (change === "cancel") {
        cancel.abort();
      } else {
        cache.close();
      }
      return { directory: identified(Uint8Array.of(1)), entries: [identified(Uint8Array.of(2))] };
    });
    assert.equal(result, undefined);
    assert.equal(borrowed.fd, -1);
    assert.equal(files.length, 0);
  });
}

test("selection uses the byte key beside its literal escape", { skip: process.platform !== "linux" }, async t => {
  const { cache, path, signal, dir, refresh } = await fixture(t);
  await writeFile(Buffer.concat([Buffer.from(dir + "/"), Buffer.of(255)]), "");
  await writeFile(join(dir, "\\xFF"), "");
  await refresh(null);
  let observed;
  await cache.observeSelection({ path, selected: ["\0ff", "\\xFF"] }, signal, async (_, names) => {
    observed = names;
    return { directory: identified(Uint8Array.of(1)), entries: names.map(() => ({ kind: "missing" })) };
  });
  assert.deepEqual(observed, [Buffer.of(255), "\\xFF"]);
});
