import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { FolderCache } from "../src/folderCache.ts";
import { folderRows } from "../src/folderRows.ts";

test("unfiltered rows share only the last matching snapshot, direction and collator", () => {
  const entries = Object.freeze([
    { name: "Photo 10", kind: "file" },
    { name: "\0ff", label: "Photo 2", kind: "file" },
    { name: "Archive", kind: "directory" },
    { name: "\\xFF", label: "Photo 2", kind: "file" },
    { name: "Work", kind: "directory" },
  ]);
  const snapshot = { entries };
  const original = folderRows(snapshot, "ascending", "");
  assert.equal(folderRows(snapshot, "ascending", ""), original);
  assert.deepEqual(original.rows, [entries[2], entries[4], entries[1], entries[3], entries[0]]);
  assert.equal(original.byName.get("\0ff"), entries[1]);
  assert.equal(original.byName.get("\\xFF"), entries[3]);
  const matches = folderRows(snapshot, "ascending", "PHOTO 2");
  assert.deepEqual(matches.rows, [entries[1], entries[3]]);
  assert.notEqual(folderRows(snapshot, "ascending", "PHOTO 2"), matches);
  assert.equal(folderRows(snapshot, "ascending", ""), original);

  const reversed = folderRows(snapshot, "descending", "");
  assert.deepEqual(reversed.rows, [entries[4], entries[2], entries[0], entries[1], entries[3]]);
  assert.equal(folderRows(snapshot, "descending", ""), reversed);
  assert.notEqual(folderRows(snapshot, "ascending", ""), original);
  const lexical = new Intl.Collator("en", { numeric: false });
  const byText = folderRows(snapshot, "ascending", "", lexical);
  assert.equal(byText.rows[2], entries[0]);
  assert.equal(folderRows(snapshot, "ascending", "", lexical), byText);
  assert.notEqual(folderRows({ entries }, "ascending", "", lexical), byText);
});

test("only completed successful reads can share an empty result", () => {
  for (const pending of [undefined, { entries: [], error: "EACCES" }]) {
    assert.notEqual(folderRows(pending, "ascending", ""), folderRows(pending, "ascending", ""));
  }
  const empty = { entries: [] };
  assert.equal(folderRows(empty, "ascending", ""), folderRows(empty, "ascending", ""));
});

test("an evicted folder returns a fresh index for a replacement under the same name", async t => {
  const root = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(root, { recursive: true });
  const home = await mkdtemp(join(root, "files-order-"));
  const cache = new FolderCache(home);
  t.after(async () => {
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  await mkdir(join(home, "Photos"));
  const key = "Lake.jpg";
  await writeFile(join(home, "Photos", key), "");
  await cache.preload("Photos");
  const previous = folderRows(cache.get("Photos"), "ascending", "");
  assert.equal(previous.byName.get(key).kind, "file");
  // A refresh hides the snapshot from a new reader. A current reader
  // still sees the previous listing until the cache actually drops it.
  for (let i = 0; i < 20 && cache.get("Photos", true); i++) {
    await mkdir(join(home, String(i)));
    await cache.preload(String(i));
  }
  assert.equal(cache.get("Photos", true), undefined);
  await rm(join(home, "Photos", key));
  await mkdir(join(home, "Photos", key));
  await cache.preload("Photos");
  const next = folderRows(cache.get("Photos"), "ascending", "");
  assert.equal(next.byName.get(key).kind, "directory");
  assert.equal(previous.byName.get(key).kind, "file");
});
