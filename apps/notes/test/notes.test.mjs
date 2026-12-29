import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readdir, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

// Only the data controller runs. No window, native module or real home directory.
const root = fileURLToPath(new URL("../../../build/", import.meta.url));
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "notes-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "controller.mjs");
await build({
  stdin: {
    contents: `
      export { LiveDb, setDb } from "@rouge-kit/live-query";
      export { LOCAL_LIBRARY, openNotesDb, prepareLibrary } from "./library.ts";
      export { useNotes } from "./useNotes.ts";
    `,
    resolveDir: fileURLToPath(new URL("../src/", import.meta.url)),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const url = pathToFileURL(bundle).href;
const { LiveDb, LOCAL_LIBRARY, openNotesDb, prepareLibrary, setDb, useNotes } = await import(url);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

function observe(t, db, ids = [LOCAL_LIBRARY]) {
  setDb(db);
  const renders = ids.map(() => []);
  function Reader({ library, index }) {
    renders[index].push(useNotes(library));
    return null;
  }
  let tree;
  act(() => {
    tree = create(ids.map((library, index) => createElement(Reader, { key: index, library, index })));
  });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  return renders;
}

test("one commit gives the list, editor and selection to the very next render", async t => {
  const db = await openNotesDb(join(dir, "edits"));
  const [seen] = observe(t, db);
  assert.equal(seen[0].note, undefined);
  assert.equal(seen[0].notes.length, 0);

  const commit = action => {
    const before = db.stats.publishes;
    const first = seen.length;
    act(action);
    assert.equal(db.stats.publishes, before + 1);
    assert.equal(seen.length, first + 1);
    return seen[first];
  };

  const added = commit(seen[0].create);
  assert.equal(added.notes.length, 1);
  assert.equal(added.note.noteId, added.notes[0].noteId);
  const titled = commit(() => added.changeTitle("Café — 海"));
  assert.equal(titled.note.title, "Café — 海");
  assert.equal(titled.notes[0].title, "Café — 海");
  const pasted = commit(() => titled.changeBody("First line\n\n🪴"));
  assert.equal(pasted.note.body, "First line\n\n🪴");
  assert.equal(pasted.notes[0].preview, pasted.note.body);
  const cleared = commit(() => pasted.changeBody(""));
  assert.equal(cleared.note.body, "");
  assert.equal(cleared.notes[0].preview, "");
  const other = commit(cleared.create);
  assert.notEqual(other.note.noteId, added.note.noteId);
  const back = commit(() => other.select(added.note.noteId));
  assert.equal(back.note.title, titled.note.title);
});

test("two readers share each list and editor read, including during a burst", async t => {
  const db = await openNotesDb(join(dir, "shared"));
  const [a, b] = observe(t, db, [LOCAL_LIBRARY, LOCAL_LIBRARY]);
  assert.equal(db.stats.queryRuns, 2);
  act(a[0].create);
  assert.equal(db.stats.queryRuns, 4);
  assert.equal(a[1].notes, b[1].notes);
  assert.equal(a[1].note, b[1].note);

  const body = "🌿".repeat(160);
  act(() => {
    b[1].changeBody(body);
    b[1].changeBody(body + " after the preview");
  });
  assert.equal(db.stats.queryRuns, 8);
  assert.equal(a.at(-1).notes, b.at(-1).notes);
  assert.equal(a.at(-1).note, b.at(-1).note);
  assert.equal(a.at(-1).notes[0].preview, "🌿".repeat(120));
  assert.equal(a.at(-1).note.body, body + " after the preview");
});

test("the first library belongs only to this app and this home", async t => {
  const home = join(dir, "first-home");
  const db = await openNotesDb(home);
  const [seen] = observe(t, db);
  act(seen[0].create);
  act(() => seen.at(-1).changeBody("Only in this library"));
  assert.deepEqual(await readdir(home), ["apps"]);
  assert.deepEqual(await readdir(join(home, "apps")), ["com.rougeos.Notes"]);
  assert.deepEqual(await readdir(join(home, "apps", "com.rougeos.Notes")), ["data"]);
  const second = await openNotesDb(join(dir, "another-home"));
  try {
    assert.equal(second.get("SELECT count(*) AS count FROM notes").count, 0);
  } finally {
    second.raw.close();
  }
});

test("edits arriving together see the last commit and a late edit cannot change the selection", async t => {
  const db = await openNotesDb(join(dir, "burst"));
  const [seen] = observe(t, db);
  act(seen[0].create);
  const initial = seen.at(-1);
  act(() => {
    initial.changeTitle("A");
    initial.changeTitle("AB");
    initial.changeBody("Text");
  });
  assert.equal(seen.at(-1).failure, undefined);
  assert.equal(seen.at(-1).note.title, "AB");
  assert.equal(seen.at(-1).note.body, "Text");
  assert.equal(seen.at(-1).note.revision, 3);
  const first = seen.at(-1);
  act(first.create);
  const second = seen.at(-1);
  act(() => first.changeBody("Late"));
  assert.equal(seen.at(-1).failure, undefined);
  assert.equal(seen.at(-1).note.noteId, second.note.noteId);
  assert.deepEqual(seen.at(-1).notes.map(row => row.preview), ["", "Text"]);
});

test("an abrupt process exit preserves the edit and selection independently in both libraries", async t => {
  const home = join(dir, "reopen");
  const other = 2;
  const child = spawnSync(process.execPath, ["--input-type=module", "-e", `
    import { createElement } from "react";
    import { act, create } from "react-test-renderer";
    import { openNotesDb, setDb, useNotes } from ${JSON.stringify(url)};
    globalThis.IS_REACT_ACT_ENVIRONMENT = true;
    const db = await openNotesDb(process.env.HOME);
    setDb(db);
    db.transaction(() => {
      db.run("INSERT INTO libraries VALUES (2, 'fixture')", [], ["libraries"]);
      for (const library of [1, 2]) {
        for (let i = 0; i < 40; i++) {
          db.run("INSERT INTO notes (library_id, note_id, title, body) VALUES (?, ?, ?, ?)",
            [library, String(i), "Title " + i, "Library " + library], ["notes"]);
        }
      }
    });
    const states = [];
    function Reader({ library }) {
      states[library] = useNotes(library);
      return null;
    }
    act(() => {
      create([1, 2].map(library => createElement(Reader, { key: library, library })));
    });
    act(() => states[1].select("7"));
    act(() => states[2].select("7"));
    act(() => states[2].changeTitle("Other title"));
    act(() => states[1].changeBody("Last edit before exit"));
    process.exit(0);
  `], { cwd: dir, env: { ...process.env, HOME: home }, encoding: "utf8", timeout: 10000 });
  assert.equal(child.status, 0, child.stderr);

  const db = await openNotesDb(home);
  const [left, right] = observe(t, db, [LOCAL_LIBRARY, other]);
  assert.equal(left[0].notes.length, 40);
  assert.equal(right[0].notes.length, 40);
  assert.equal(left[0].note.noteId, "7");
  assert.equal(right[0].note.noteId, "7");
  assert.equal(left[0].note.title, "Title 7");
  assert.equal(left[0].note.body, "Last edit before exit");
  assert.equal(right[0].note.title, "Other title");
  assert.equal(right[0].note.body, "Library 2");
  act(() => left[0].select("15"));
  assert.equal(left.at(-1).note.noteId, "15");
  assert.equal(right.length, 1);
  act(() => left.at(-1).changeTitle("Left"));
  assert.equal(right.length, 1);
  assert.equal(right[0].notes.find(row => row.noteId === "15").title, "Title 15");
});

test("a failed selection rolls back creation, and a locked edit stays visible for retry", async t => {
  const home = join(dir, "locked");
  const db = await openNotesDb(home);
  const [seen] = observe(t, db);
  const current = () => seen.at(-1);
  act(current().create);
  const original = current().note;
  const before = db.stats.publishes;
  db.raw.exec(`CREATE TRIGGER refuse BEFORE UPDATE ON selections BEGIN SELECT RAISE(ABORT, 'blocked'); END;`);
  act(current().create);
  assert.equal(current().failure, "create");
  assert.equal(db.stats.publishes, before);
  assert.equal(db.get("SELECT count(*) AS count FROM notes").count, 1);
  assert.equal(current().note, original);
  db.raw.exec("DROP TRIGGER refuse");

  const lock = await openNotesDb(home);
  try {
    lock.raw.exec("BEGIN IMMEDIATE");
    act(() => current().changeTitle("Held title"));
    act(() => current().changeBody("Held body"));
    assert.equal(current().failure, "save");
    assert.equal(current().note.body, "Held body");
    assert.equal(current().note.title, "Held title");
    assert.equal(current().notes[0].title, "");
    assert.equal(db.stats.publishes, before);
  } finally {
    lock.raw.close();
  }
  act(current().create);
  assert.equal(current().note.noteId, original.noteId);
  act(current().retry);
  assert.equal(current().failure, undefined);
  assert.equal(current().notes[0].title, "Held title");
  assert.equal(current().notes[0].preview, "Held body");
  assert.equal(current().note.revision, 1);
});

test("a conflicting revision can be kept as a copy without replacing the newer text", async t => {
  const db = await openNotesDb(join(dir, "conflict"));
  const [seen] = observe(t, db);
  act(seen[0].create);
  const editor = seen.at(-1);
  act(() => db.run("UPDATE notes SET body = 'Newer', revision = 1", [], ["notes"]));
  act(() => editor.changeBody("My edit"));
  assert.equal(seen.at(-1).failure, "conflict");
  assert.equal(seen.at(-1).note.body, "My edit");
  act(seen.at(-1).retry);
  assert.equal(seen.at(-1).failure, undefined);
  assert.equal(seen.at(-1).note.body, "My edit");
  assert.deepEqual(seen.at(-1).notes.map(row => row.preview), ["My edit", "Newer"]);
});

test("upgrade preserves each library, rolls back on error and refuses a newer version", async () => {
  const db = await LiveDb.open(join(dir, "upgrade.sqlite"));
  try {
    db.raw.exec(`
      CREATE TABLE libraries (library_id INTEGER PRIMARY KEY, adapter TEXT NOT NULL) STRICT;
      CREATE TABLE notes (
        id INTEGER PRIMARY KEY, library_id INTEGER NOT NULL REFERENCES libraries, note_id TEXT NOT NULL,
        title TEXT NOT NULL, body TEXT NOT NULL, UNIQUE(library_id, note_id)
      ) STRICT;
      CREATE INDEX notes_by_library ON notes(library_id, id DESC);
      INSERT INTO libraries VALUES (1, 'local'), (2, 'local');
      INSERT INTO notes VALUES (1, 1, 'a', 'One', ''), (2, 1, 'b', 'Two', 'Kept'), (3, 2, 'a', 'Three', '');
      PRAGMA user_version = 1;
      CREATE TABLE selections (prior TEXT);
    `);
    assert.throws(() => prepareLibrary(db), /already exists/);
    assert.equal(db.get("PRAGMA user_version").user_version, 1);
    assert.throws(() => db.get("SELECT revision FROM notes"), /no such column/);
    db.raw.exec("DROP TABLE selections");
    prepareLibrary(db);
    prepareLibrary(db);
    const restored = () => db.raw.all(`SELECT title, body, revision FROM notes JOIN selections
      USING(library_id, note_id) ORDER BY library_id`).map(row => [row.title, row.body, row.revision]);
    assert.deepEqual(restored(), [["Two", "Kept", 0], ["Three", "", 0]]);
    db.raw.exec("PRAGMA user_version = 99");
    assert.throws(() => prepareLibrary(db), /Unsupported/);
    assert.equal(db.get("PRAGMA user_version").user_version, 99);
    assert.deepEqual(restored(), [["Two", "Kept", 0], ["Three", "", 0]]);
  } finally {
    db.raw.close();
  }
});
