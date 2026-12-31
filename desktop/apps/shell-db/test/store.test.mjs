// The desktop's database (src/store.ts): a full disk ends nothing, a broken file is put aside, and each
// file is opened and written by itself.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { RETRY_MS } from "../src/store.ts";
import { sqlite, store, table } from "./sqlite.mjs";

const folders = [];
after(() => folders.forEach(folder => rmSync(folder, { recursive: true, force: true })));
const path = () => {
  folders.push(mkdtempSync(join(tmpdir(), "t1864-")));
  return join(folders.at(-1), "notices.db");
};

const row = id => ({ id, value: `v${id}` });
const inFile = at => {
  const file = sqlite(at);
  const ids = file.all("SELECT id FROM told ORDER BY id").map(r => r.id);
  file.close();
  return ids;
};

test("what is put is in the file for the next start", async () => {
  const at = path();
  const first = await store(at);
  first.store.put("told", row("a"));
  first.store.put("told", row("b"));
  first.store.remove("told", "a");
  first.file.close();
  assert.deepEqual((await store(at)).store.all("told").map(r => r.id), ["b"]);
});

test("what is put in memory alone is never in the file", async () => {
  const at = path();
  const made = await store(at);
  made.store.putInMemory("told", row("passes"));
  made.store.put("told", row("a"));
  assert.deepEqual(made.store.all("told").map(r => r.id).sort(), ["a", "passes"]);
  made.store.remove("told", "passes");
  made.store.save();
  assert.deepEqual(inFile(at), ["a"]);
});

test("several changes together are written once and told once, also with others inside them", async () => {
  const at = path();
  const { store: told, counts } = await store(at);
  told.together(() => {
    told.put("told", row("a"));
    told.together(() => told.put("told", row("b")));
    told.remove("told", "a");
    assert.deepEqual([inFile(at), counts], [[], { written: 0, told: 0 }]);
  });
  assert.deepEqual([inFile(at), counts], [["b"], { written: 1, told: 1 }]);
  told.put("told", row("c"));
  assert.deepEqual([inFile(at), counts], [["b", "c"], { written: 2, told: 2 }], "and a change alone is written by itself again");
});

test("a change that is undone is not written later, and what waited before it still is", async () => {
  const at = path();
  const { store: told, file } = await store(at);
  told.putInMemory("told", row("passes"));
  file.exec("PRAGMA query_only = 1");
  told.put("told", row("a"));
  assert.throws(() => told.together(() => {
    told.put("told", { id: "passes", value: "is kept" });
    throw new Error("x");
  }), /x/);
  file.exec("PRAGMA query_only = 0");
  told.save();
  assert.deepEqual(inFile(at), ["a"]);
});

test("where one of several changes together throws, none is left", async () => {
  const at = path();
  const { store: told } = await store(at);
  told.put("told", row("a"));
  assert.throws(() => told.together(() => {
    told.put("told", row("b"));
    told.together(() => told.remove("told", "a"));
    throw new Error("x");
  }), /x/);
  assert.deepEqual([told.all("told").map(r => r.id), inFile(at)], [["a"], ["a"]]);
  told.put("told", row("c"));
  assert.deepEqual(inFile(at), ["a", "c"]);
});

test("a full disk: nothing ends, the rows stay, and are written with the next change", async () => {
  const at = path();
  const made = await store(at);
  made.store.put("told", row("a"));
  made.file.exec("PRAGMA max_page_count = 1");
  const big = "x".repeat(100_000);
  made.store.put("told", { id: "b", value: big });
  assert.equal(made.store.get("told", "b").value, big, "shown all the same");
  made.store.put("told", row("c"));
  made.store.put("told", { id: "d", value: big });
  assert.deepEqual(made.logged, ["[notices] the file could not be written: Error 13"], "said once, with nothing of what it was to write");
  assert.deepEqual(made.waits.map(w => [w.ms, w.isOff]), [[RETRY_MS, false]], "one wait, not one a failure");
  made.file.exec("PRAGMA max_page_count = 100000");
  made.store.put("told", row("e"));
  assert.deepEqual(inFile(at), ["a", "b", "c", "d", "e"]);
  assert.equal(made.waits[0].isOff, true, "nothing waits any more");
});

test("a write that failed is tried once more by the clock, and no clock runs when nothing waits", async () => {
  const at = path();
  const made = await store(at);
  made.store.put("told", row("a"));
  assert.equal(made.waits.length, 0);
  made.file.exec("PRAGMA max_page_count = 1");
  made.store.put("told", { id: "b", value: "x".repeat(100_000) });
  made.file.exec("PRAGMA max_page_count = 100000");
  made.waits[0].run();
  assert.deepEqual(inFile(at), ["a", "b"]);
  assert.equal(made.waits.length, 1);
});

test("a change writes the rows that changed and no others", async () => {
  const written = [];
  const made = await store(path(), {
    open: at => {
      const file = sqlite(at);
      return { ...file, run: (sql, params) => (written.push(params[0]), file.run(sql, params)) };
    },
  });
  made.store.put("told", row("a"));
  made.store.put("told", row("b"));
  made.store.remove("told", "a");
  assert.deepEqual(written, ["a", "b", "a"]);
});

test("a broken file is put aside, never deleted, and a new one made", async () => {
  const at = path();
  writeFileSync(at, "this is no database, and long enough to be read as one".repeat(100));
  writeFileSync(`${at}.broken-1`, "from before");
  const made = await store(at);
  assert.equal(readFileSync(`${at}.broken-1`, "utf8"), "from before");
  assert.match(readFileSync(`${at}.broken-2`, "utf8"), /^this is no database/);
  assert.deepEqual(made.logged, ["[notices] the file is broken, or of another version, and is put aside: Error 26"]);
  made.store.put("told", row("a"));
  assert.deepEqual(inFile(at), ["a"]);
});

test("a file of another version is put aside", async () => {
  const at = path();
  const other = sqlite(at);
  other.exec("PRAGMA user_version = -1");
  other.close();
  await store(at);
  assert.ok(existsSync(`${at}.broken-1`));
});

test("a file that cannot be opened for another reason is left, and the notices are in memory", async () => {
  const at = path();
  writeFileSync(at, "");
  const made = await store(at, {
    open: () => {
      throw Object.assign(new Error("database or disk is full"), { errcode: 13 });
    },
  });
  made.store.put("told", row("a"));
  assert.equal(made.store.get("told", "a").value, "va");
  assert.ok(existsSync(at) && !existsSync(`${at}.broken-1`));
  assert.deepEqual(made.logged, ["[notices] the file cannot be used, so the notices are in memory only: Error 13"]);
});

test("nothing temporary goes to the disk", async () => {
  const made = await store(path());
  assert.deepEqual(made.shown.all("PRAGMA temp_store").map(r => r.temp_store), [2]);
});

const notWritable = file => file.exec("PRAGMA max_page_count = 1");
const big = "x".repeat(100_000);

test("a file that cannot be written while a value changes twenty times: each is shown at once", async () => {
  const at = path();
  const made = await store(at);
  made.store.put("told", row("a"));
  notWritable(made.file);
  const before = made.counts.told;
  for (let n = 1; n <= 20; n += 1) {
    made.store.put("told", { id: "volume", value: `${n} ${big}` });
    assert.equal(made.store.get("told", "volume").value, `${n} ${big}`);
    assert.equal(made.counts.told, before + n, "the screen is told of each");
  }
  assert.deepEqual([made.logged.length, made.waits.length, inFile(at)], [1, 1, ["a"]]);
  made.file.exec("PRAGMA max_page_count = 100000");
  made.waits[0].run();
  assert.deepEqual(inFile(at), ["a", "volume"]);
});

test("one broken file is put aside, and the other is as it was", async () => {
  const at = path();
  const other = path();
  const two = () => store(at, { tables: [table("told"), table("pins", "other")], others: { other } });
  const first = await two();
  first.store.put("told", row("a"));
  first.store.put("pins", row("p"));
  Object.values(first.files).forEach(file => file.close());
  writeFileSync(at, "this is no database, and long enough to be read as one".repeat(100));

  const made = await two();
  assert.ok(existsSync(`${at}.broken-1`) && !existsSync(`${other}.broken-1`));
  assert.deepEqual([made.store.all("told"), made.store.all("pins").map(r => r.id)], [[], ["p"]]);
  made.store.put("told", row("b"));
  made.store.put("pins", row("q"));
  assert.deepEqual(inFile(at), ["b"]);
  const file = sqlite(other);
  assert.deepEqual(file.all("SELECT id FROM pins ORDER BY id").map(r => r.id), ["p", "q"]);
  file.close();
});

test("a file that cannot be written holds up no other file", async () => {
  const other = path();
  const made = await store(path(), { tables: [table("told"), table("pins", "other")], others: { other } });
  notWritable(made.files.notices);
  made.store.put("told", { id: "a", value: big });
  made.store.put("pins", row("p"));
  const file = sqlite(other);
  assert.deepEqual(file.all("SELECT id FROM pins").map(r => r.id), ["p"]);
  file.close();
});

test("a part that throws while it writes leaves nothing half written, for itself or another", async () => {
  const at = path();
  const other = path();
  const made = await store(at, { tables: [table("told"), table("pins", "other")], others: { other } });
  made.store.put("told", row("a"));
  assert.throws(() => made.store.together(() => {
    made.store.put("pins", row("p"));
    made.store.put("told", row("b"));
    throw new Error("x");
  }), /x/);
  // The next change of another part takes nothing of it along.
  made.store.put("told", row("c"));
  made.store.put("pins", row("q"));
  assert.deepEqual([made.store.all("told").map(r => r.id), inFile(at)], [["a", "c"], ["a", "c"]]);
  const file = sqlite(other);
  assert.deepEqual(file.all("SELECT id FROM pins").map(r => r.id), ["q"]);
  file.close();
});

test("tables given later to a file that is open are read from it", async () => {
  const at = path();
  const first = await store(at, { tables: [table("told"), table("pins")] });
  first.store.put("pins", row("p"));
  first.file.close();

  const made = await store(at);
  await made.database.give([table("pins")]);
  assert.deepEqual([made.store.all("pins").map(r => r.id), made.logged], [["p"], []]);
});

/** The bytes of a database and of what lies beside it, but the index of its log, which a reader writes. */
const bytes = at => ["", "-wal", "-journal"].map(suffix => (existsSync(at + suffix) ? readFileSync(at + suffix).toString("base64") : ""));

/** `table`, as a newer version of its part has it. */
const newer = name => ({ ...table(name), columns: `${table(name).columns}, more TEXT NOT NULL DEFAULT 'none', note TEXT` });
const held = (at, sql) => {
  const file = sqlite(at);
  const rows = file.all(sql).map(r => ({ ...r }));
  file.close();
  return rows;
};
const shownRows = made => made.store.all("told").map(r => ({ ...r }));

test("a column more: the older version shows the rows, and its writes leave the newer columns as they were", async () => {
  const at = path();
  const first = await store(at, { tables: [newer("told")] });
  for (const id of ["changed", "removed", "left"]) {
    first.store.put("told", { ...row(id), more: `more of ${id}`, note: "n" });
  }
  first.file.close();

  const older = await store(at);
  assert.deepEqual(shownRows(older), [row("changed"), row("removed"), row("left")]);
  older.store.put("told", { id: "changed", value: "by the older" });
  older.store.put("told", row("added"));
  older.store.remove("told", "removed");
  older.file.close();
  assert.deepEqual(older.logged, []);

  const again = await store(at, { tables: [newer("told")] });
  assert.deepEqual(shownRows(again).sort((a, b) => a.id.localeCompare(b.id)), [
    { id: "added", value: "vadded", more: "none", note: null },
    { id: "changed", value: "by the older", more: "more of changed", note: "n" },
    { id: "left", value: "vleft", more: "more of left", note: "n" },
  ]);
  assert.deepEqual(again.logged, []);
});

test("a column that the file lacks is read as its default and added to the file, with the number as it was", async () => {
  const at = path();
  const older = await store(at);
  older.store.put("told", row("a"));
  older.file.close();

  const made = await store(at, { tables: [newer("told")] });
  assert.deepEqual(shownRows(made), [{ ...row("a"), more: "none", note: null }]);
  made.store.put("told", { ...row("a"), more: "m", note: "n" });
  made.file.close();
  assert.deepEqual(held(at, "SELECT * FROM told"), [{ ...row("a"), more: "m", note: "n" }]);
  assert.deepEqual([held(at, "PRAGMA user_version"), made.logged], [[{ user_version: 1 }], []]);

  const back = await store(at);
  assert.deepEqual(shownRows(back), [row("a")]);
});

test("a table more is left as it is", async () => {
  const at = path();
  const first = await store(at, { tables: [table("told"), table("pins")] });
  first.store.put("pins", row("p"));
  first.file.close();

  const older = await store(at);
  older.store.put("told", row("a"));
  older.file.close();
  assert.deepEqual([held(at, "SELECT * FROM pins"), inFile(at), older.logged], [[row("p")], ["a"], []]);
});

// Columns that nothing here could write a row beside, or give a value: in the first part's table, and in
// a later one's.
const UNFIT = [
  ["a column not known here that a row needs", "id TEXT PRIMARY KEY, value TEXT NOT NULL, more TEXT NOT NULL", table, "more is a column not known here, with no default"],
  ["a key not known here", "id TEXT, value TEXT NOT NULL, more TEXT, PRIMARY KEY (id, more)", table, "more is a column not known here, with no default"],
  ["a column that a row needs and the file lacks", "id TEXT PRIMARY KEY, value TEXT NOT NULL", name => ({ ...table(name), columns: `${table(name).columns}, more TEXT NOT NULL` }), "more is not in the file and has no default"],
];
for (const [what, columns, known, why] of UNFIT) {
  for (const [whose, broken] of [["the first part's", 0], ["a later part's", 1]]) {
    test(`a sound file with ${what}, in ${whose} table: left byte for byte, the log says why, and every part has its store`, async () => {
      const at = path();
      const other = path();
      const tables = [table("told"), table("pins")].map((of, i) => (i === broken ? known(of.name) : of));
      const file = sqlite(at);
      tables.forEach((of, i) => file.exec(`CREATE TABLE ${of.name} (${i === broken ? columns : of.columns})`));
      file.exec("PRAGMA user_version = 1");
      file.close();
      const before = bytes(at);

      const made = await store(at, { tables: [tables[0]], others: { other } });
      for (const given of [[tables[1]], [table("layout", "other")]]) {
        await made.database.give(given);
      }
      const shownRow = { ...row("b"), ...(broken === 0 && known !== table && { more: "m" }) };
      made.store.put("told", shownRow);
      made.store.put("layout", row("l"));

      assert.deepEqual(bytes(at), before);
      assert.ok(!existsSync(`${at}.broken-1`));
      assert.deepEqual(made.logged, [`[notices] the file cannot be used, so the notices are in memory only: ${tables[broken].name}.${why}`]);
      assert.ok(made.store.get("told", "b"), "shown all the same");
      assert.deepEqual(held(other, "SELECT id FROM layout"), [{ id: "l" }]);
    });
  }
}

test("a row that the table cannot hold leaves the file byte for byte, a missing column or not", async () => {
  const at = path();
  const file = sqlite(at);
  file.exec("CREATE TABLE told (id TEXT PRIMARY KEY, value TEXT); INSERT INTO told VALUES ('a', NULL); PRAGMA user_version = 1");
  file.close();
  const before = bytes(at);
  const made = await store(at, { tables: [newer("told")] });
  assert.deepEqual([bytes(at), made.logged.length], [before, 1]);
});

test("a part whose table the file cannot make costs no part its store, and the file is left", async () => {
  const at = path();
  const made = await store(at);
  made.file.exec("PRAGMA query_only = 1");
  await made.database.give([table("layout")]);
  await made.database.give([table("pins")]);
  made.store.put("layout", row("l"));
  made.store.put("told", row("a"));
  assert.deepEqual([made.store.get("layout", "l").value, made.store.get("told", "a").value, inFile(at)], ["vl", "va", []]);
  assert.equal(made.logged.length, 1);
});

test("a table with no file is there at once, and nothing of it goes to a file", async () => {
  const at = path();
  const made = await store(at);
  const kept = made.database.keep({ name: "volume", columns: "id TEXT PRIMARY KEY, value TEXT NOT NULL" });
  kept.put("volume", row("v"));
  made.store.put("told", row("a"));
  assert.deepEqual([kept.get("volume", "v").value, made.files.notices.all("SELECT name FROM sqlite_schema WHERE name = 'volume'"), inFile(at), made.logged], ["vv", [], ["a"], []]);
  assert.throws(() => made.database.give([table("volume")]), /volume/);
});

test("a table is given once, and behind a file there is", async () => {
  const made = await store(path());
  assert.throws(() => made.database.give([table("told")]), /told/);
  assert.throws(() => made.database.give([table("pins", "nowhere")]), /pins/);
});

test("a file of a newer version is left: nothing is written to it, and it is said once", async () => {
  const made = await store(path(), { open: () => ({ reason: "newer" }) });
  made.store.put("told", row("a"));
  assert.equal(made.store.get("told", "a").value, "va");
  assert.deepEqual(made.logged, ["[notices] the file is of a newer version and is left as it is, so the notices are in memory only"]);
});
