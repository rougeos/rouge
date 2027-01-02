import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { FolderCache } from "../src/folderCache.ts";
import { folderIndex, folderRows, shortenedRows } from "../src/folderRows.ts";
import { setLanguage } from "@rouge-kit/intl";

test("unfiltered rows share only the last matching snapshot, direction and collator", t => {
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
  t.mock.method(lexical, "resolvedOptions", () => assert.fail("unfiltered rows need no search language"));
  const byText = folderRows(snapshot, "ascending", "", lexical);
  assert.equal(byText.rows[2], entries[0]);
  assert.equal(folderRows(snapshot, "ascending", "", lexical), byText);
  assert.notEqual(folderRows({ entries }, "ascending", "", lexical), byText);
});

test("search uses the sort language for both the displayed name and the query", () => {
  const tr = new Intl.Collator("tr-TR");
  const en = new Intl.Collator("en-US");
  const file = { name: "IRIS", kind: "file" };
  const labeled = { name: "Work", label: "ırıs", kind: "directory" };
  const snapshot = { entries: [file, labeled] };
  const original = folderRows(snapshot, "ascending", "", tr);
  for (const query of ["IRIS", "ırıs"]) {
    const result = folderRows(snapshot, "ascending", query, tr);
    assert.deepEqual(result.rows, [labeled, file]);
    assert.equal(result.byName.get("Work"), labeled);
    assert.equal(result.byName.has("ırıs"), false);
  }
  assert.deepEqual(folderRows(snapshot, "ascending", "iris", tr).rows, []);
  assert.deepEqual(folderRows(snapshot, "ascending", "iris", en).rows, [file]);
  assert.deepEqual(folderRows(snapshot, "ascending", "work", en).rows, []);
  assert.equal(folderRows(snapshot, "ascending", "", tr), original);
});

test("equivalent spellings match together but keep their accents and distinct selection keys", () => {
  const first = { name: "Café", kind: "file" };
  const second = { name: "Cafe\u0301", kind: "file" };
  const other = { name: "Cafè", kind: "file" };
  const snapshot = { entries: [second, first, other] };
  const en = new Intl.Collator("en", { sensitivity: "base" });
  for (const query of ["CAFÉ", "CAFE\u0301"]) {
    const result = folderRows(snapshot, "ascending", query, en);
    assert.deepEqual(result.rows, [second, first]);
    assert.equal(result.byName.get(first.name), first);
    assert.equal(result.byName.get(second.name), second);
  }
  assert.deepEqual(folderRows(snapshot, "ascending", "Cafe", en).rows, []);
  const replacement = { ...second };
  const next = folderRows({ entries: [replacement] }, "ascending", "Café", en);
  assert.equal(next.byName.get(second.name), replacement);
  assert.equal(next.byName.has(first.name), false);
});

test("a selection can borrow the exact-name index before or after sorting without ordering a folder", () => {
  const entries = [
    { name: "Z", kind: "directory" },
    { name: "\xFF", kind: "file" },
    { name: "\0ff", kind: "file" },
  ];
  const snapshot = { entries };
  const beforeView = { entries: ["One", "Two"].map(name => ({
    name, kind: "file", get label() { assert.fail("indexing names compared display labels"); },
  })) };
  assert.equal(folderIndex(beforeView).size, 2);
  const names = folderIndex(snapshot);
  assert.equal(names.get("\xFF"), entries[1]);
  assert.equal(names.get("\0ff"), entries[2]);
  assert.equal(folderIndex(snapshot), names);
  assert.equal(folderRows(snapshot, "ascending", "").byName, names);
  const reversed = folderRows(snapshot, "descending", "");
  assert.equal(folderIndex(snapshot), reversed.byName);
  assert.equal(folderRows(snapshot, "descending", ""), reversed);
  assert.notEqual(folderRows(snapshot, "ascending", "Z").byName, names);
  assert.notEqual(folderIndex({ entries }), names);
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

test("names are sorted, searched and shortened in the app's language, as it is now", async t => {
  const catalogs = await mkdtemp(fileURLToPath(new URL("../../../build/files-order-", import.meta.url)));
  t.after(async () => {
    setLanguage("en");
    await rm(catalogs, { recursive: true, force: true });
  });
  for (const language of ["sv", "tr"]) {
    await writeFile(join(catalogs, `${language}.json`), JSON.stringify({ language, isDeclared: true, messages: {} }));
  }
  const file = name => ({ name, kind: "file" });
  const snapshot = { entries: [file("Zebra"), file("\u00d6l"), file("IRIS.txt"), file("iris")] };
  const names = () => folderRows(snapshot, "ascending", "").rows.map(row => row.name);
  const short = () => [...shortenedRows(snapshot).values()].map(row => row.label);
  assert.deepEqual(names().slice(-2), ["\u00d6l", "Zebra"]);
  assert.deepEqual(short(), []);

  assert.equal(setLanguage("sv", catalogs), "sv");
  assert.deepEqual(names().slice(-2), ["Zebra", "\u00d6l"]);

  // In Turkish "IRIS" is not "iris": the file can be shown without its ending.
  assert.equal(setLanguage("tr", catalogs), "tr");
  assert.deepEqual(short(), ["IRIS"]);
  assert.deepEqual(folderRows(snapshot, "ascending", "\u0131r\u0131s").rows.map(row => row.name), ["IRIS.txt"]);
});
