import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFile, mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { messageId } from "../../../kit/packages/intl/src/transform.mjs";
import { build } from "esbuild";
import { addonPath } from "@rouge-kit/react/addon";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

// Real components and controller, with no native host or real home directory.
const root = fileURLToPath(new URL("../../../build/", import.meta.url));
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "notes-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "controller.mjs");
await build({
  stdin: {
    contents: `
      export { Notes } from "./notes.tsx";
      export { List, DocumentEditor, SearchField, Button } from "@rouge-kit/components";
      export { native, SurfaceContext, WindowActionsContext } from "@rouge-kit/react";
      export { CommandRegistry, CommandWindow, CloseWindow, Quit } from "@rouge-kit/commands";
      export { LiveDb, setDb } from "@rouge-kit/live-query";
      export { LOCAL_LIBRARY, openNotesDb, prepareLibrary } from "./library.ts";
      export { trackDrafts, useNotes } from "./useNotes.ts";
      export { setLanguage } from "@rouge-kit/intl";
    `,
    resolveDir: fileURLToPath(new URL("../src/", import.meta.url)),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  plugins: [styleCompilerEsbuild({ css: fileURLToPath(new URL("../src/app.css", import.meta.url)) })],
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const url = pathToFileURL(bundle).href;
const {
  LiveDb, LOCAL_LIBRARY, openNotesDb, prepareLibrary, setDb, trackDrafts, useNotes,
  Notes, List, DocumentEditor, SearchField, Button, native, SurfaceContext, WindowActionsContext, CommandRegistry, CommandWindow, CloseWindow, Quit,
} = await import(url);
const { setLanguage } = await import(url);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const APP = "com.rougeos.Notes";
async function openFixture(home) {
  const data = join(home, "apps", APP, "data");
  await mkdir(data, { recursive: true });
  return openNotesDb(data);
}

// Most checks are about what a write does: their editors write at once, as a
// pause would. The checks of the pause itself pass `isHeld`.
function observe(t, db, ids = [LOCAL_LIBRARY], report, closing = new Set(), isHeld = false) {
  const listen = handler => {
    closing.add(handler);
    return () => closing.delete(handler);
  };
  setDb(db);
  const renders = ids.map(() => []);
  function Reader({ library, index }) {
    const notes = useNotes(library, false, report, listen);
    renders[index].push(isHeld ? notes : {
      ...notes,
      change: document => {
        notes.change(document);
        notes.flush();
      },
    });
    return null;
  }
  let tree;
  act(() => {
    tree = create(ids.map((library, index) => createElement(Reader, { key: index, library, index })));
  });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
    assert.equal(closing.size, 0);
  });
  return renders;
}

test("one commit gives the list, editor and selection to the very next render", async t => {
  const db = await openFixture(join(dir, "edits"));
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

  let created;
  const added = commit(() => { created = seen[0].create(); });
  assert.equal(added.note.noteId, created);
  assert.equal(added.notes.length, 1);
  assert.equal(added.note.noteId, added.notes[0].noteId);
  const titled = commit(() => added.change("Café — 海"));
  assert.equal(titled.note.document, "Café — 海");
  assert.equal(titled.notes[0].document, "Café — 海");
  const pasted = commit(() => titled.change("Café — 海\nFirst line\n\n🪴"));
  assert.equal(pasted.note.document, "Café — 海\nFirst line\n\n🪴");
  assert.equal(pasted.notes[0].document, pasted.note.document);
  const cleared = commit(() => pasted.change(titled.note.document));
  assert.equal(cleared.note.document, titled.note.document);
  assert.equal(cleared.notes[0].document, titled.note.document);
  const other = commit(cleared.create);
  assert.notEqual(other.note.noteId, added.note.noteId);
  const back = commit(() => other.select(added.note.noteId));
  assert.equal(back.note.document, titled.note.document);
});

test("two readers share each list and editor read, including during a burst", async t => {
  const db = await openFixture(join(dir, "shared"));
  const [a, b] = observe(t, db, [LOCAL_LIBRARY, LOCAL_LIBRARY]);
  assert.equal(db.stats.queryRuns, 2);
  act(a[0].create);
  assert.equal(db.stats.queryRuns, 4);
  assert.equal(a[1].notes, b[1].notes);
  assert.equal(a[1].note, b[1].note);

  const body = "Garden\n" + "🌿".repeat(160);
  act(() => {
    b[1].change(body);
    b[1].change(body + " after the preview");
  });
  assert.equal(db.stats.queryRuns, 8);
  assert.equal(a.at(-1).notes, b.at(-1).notes);
  assert.equal(a.at(-1).note, b.at(-1).note);
  assert.equal(a.at(-1).notes[0].document, "Garden\n" + "🌿".repeat(121));
  assert.equal(a.at(-1).note.document, body + " after the preview");
});

test("Notes needs the private data folder supplied by the system", async () => {
  const home = join(dir, "shared-home");
  await mkdir(home, { recursive: true });
  const child = spawnSync(process.execPath, ["--input-type=module", "-e", `
    import assert from "node:assert/strict";
    import { openNotesDb } from ${JSON.stringify(url)};
    await assert.rejects(openNotesDb(), /own data folder/);
  `], {
    cwd: dir, env: { ...process.env, HOME: home, KIT_APP_ID: APP, XDG_DATA_HOME: home },
    encoding: "utf8", timeout: 10000,
  });
  assert.equal(child.status, 0, child.stderr);
  assert.deepEqual(await readdir(home), []);
});

test("the first library belongs only to this app and this home", async t => {
  const home = join(dir, "first-home");
  const db = await openFixture(home);
  const [seen] = observe(t, db);
  act(seen[0].create);
  act(() => seen.at(-1).change("Only in this library"));
  assert.deepEqual(await readdir(home), ["apps"]);
  assert.deepEqual(await readdir(join(home, "apps")), ["com.rougeos.Notes"]);
  assert.deepEqual(await readdir(join(home, "apps", "com.rougeos.Notes")), ["data"]);
  const second = await openFixture(join(dir, "another-home"));
  try {
    assert.equal(second.get("SELECT count(*) AS count FROM notes").count, 0);
  } finally {
    second.raw.close();
  }
});

test("edits arriving together see the last commit and a late edit cannot change the selection", async t => {
  const db = await openFixture(join(dir, "burst"));
  const [seen] = observe(t, db);
  act(seen[0].create);
  const initial = seen.at(-1);
  act(() => {
    initial.change("A");
    initial.change("AB");
    initial.change("AB\nText");
  });
  assert.equal(seen.at(-1).failure, undefined);
  assert.equal(seen.at(-1).note.document, "AB\nText");
  assert.equal(seen.at(-1).note.revision, 3);
  const first = seen.at(-1);
  act(first.create);
  const second = seen.at(-1);
  act(() => first.change("Late"));
  assert.equal(seen.at(-1).failure, undefined);
  assert.equal(seen.at(-1).note.noteId, second.note.noteId);
  assert.deepEqual(seen.at(-1).notes.map(row => row.document), ["", "AB\nText"]);
});

test("an abrupt exit preserves edits and places for the same note ID in two libraries", async t => {
  // Leaving a WAL intact while checking its version needs Kit's SQLite
  // extension. Exercise the same crash with a rollback journal without it.
  try {
    process.env.KIT_ADDON ??= addonPath();
  } catch (error) {
    if (process.env.CI) {
      throw error;
    }
    t.diagnostic("No native module. Using a rollback journal for the crash test.");
  }
  const home = join(dir, "reopen");
  const other = 2;
  const data = join(home, "apps", APP, "data");
  await mkdir(data, { recursive: true });
  const child = spawnSync(process.execPath, ["--input-type=module", "-e", `
    import { createElement } from "react";
    import { act, create } from "react-test-renderer";
    import { openNotesDb, setDb, useNotes } from ${JSON.stringify(url)};
    globalThis.IS_REACT_ACT_ENVIRONMENT = true;
    const db = await openNotesDb();
    if (!process.env.KIT_ADDON) {
      db.raw.exec("PRAGMA journal_mode = DELETE");
    }
    setDb(db);
    db.transaction(() => {
      db.run("INSERT INTO libraries VALUES (2, 'fixture')", [], ["libraries"]);
      for (const library of [1, 2]) {
        for (let i = 0; i < 40; i++) {
          db.run("INSERT INTO notes (library_id, note_id, document) VALUES (?, ?, ?)",
            [library, String(i), "Title " + i + "\\nLibrary " + library], ["notes"]);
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
    act(() => states[2].change("Other title\\n- [ ] Library 2\\n"));
    act(() => states[1].change("Title 7\\n- [x] Last edit before exit\\n\\n"));
    states[1].flush();
    states[2].flush();
    states[1].keepPlace({ selection: { start: 14, end: 18 }, top: { at: 8, into: 0.25 } });
    states[2].keepPlace({ selection: { start: 3, end: 3 } });
    process.exit(0);
  `], {
    cwd: dir, env: { ...process.env, HOME: home, KIT_APP_ID: APP, XDG_DATA_HOME: data },
    encoding: "utf8", timeout: 10000,
  });
  assert.equal(child.status, 0, child.stderr);

  const db = await openFixture(home);
  const [left, right] = observe(t, db, [LOCAL_LIBRARY, other]);
  assert.equal(left[0].notes.length, 40);
  assert.equal(right[0].notes.length, 40);
  assert.equal(left[0].note.noteId, "7");
  assert.equal(right[0].note.noteId, "7");
  assert.equal(left[0].note.document, "Title 7\n- [x] Last edit before exit\n\n");
  assert.equal(right[0].note.document, "Other title\n- [ ] Library 2\n");
  assert.deepEqual(left[0].place, { selection: { start: 14, end: 18 }, top: { at: 8, into: 0.25 } });
  assert.deepEqual(right[0].place, { selection: { start: 3, end: 3 } });
  act(() => left[0].select("15"));
  assert.equal(left.at(-1).note.noteId, "15");
  assert.equal(left.at(-1).place, undefined);
  assert.equal(right.length, 1);
  act(() => left.at(-1).change("Left"));
  assert.equal(right.length, 1);
  assert.equal(right[0].notes.find(row => row.noteId === "15").document, "Title 15\nLibrary 2");
});

test("switching notes flushes the outgoing selection and scroll, before opening that note again", async t => {
  const db = await openFixture(join(dir, "switch"));
  setDb(db);
  db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, 'a', ?), (1, 'b', 'Other')",
    ["Walk\n" + "Another line\n".repeat(300)], ["notes"]);
  db.run("INSERT INTO selections VALUES (1, 'a')", [], ["selections"]);
  t.mock.method(native, "publishCommands", () => {});
  let tree;
  act(() => { tree = create(createElement(Notes, { isAppWindow: true, testID: "notes" })); });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  const input = () => tree.root.find(node => node.type === "input" && node.props.document).props;
  const select = id => act(() => tree.root.findByType(List).props.onSelectionChange([id]));
  const selection = { start: 654, end: 667 };
  const top = { at: 525, into: 0.5 };
  input().onSelectionChange(selection);
  input().onTextTopChange(top);
  select("b");
  assert.deepEqual(input().initialSelection, { start: 0, end: 0 });
  assert.equal(input().initialScroll, "start");
  input().onSelectionChange({ start: 2, end: 2 });
  select("a");
  assert.deepEqual(input().initialSelection, selection);
  assert.deepEqual(input().initialScroll, { line: top });
  select("b");
  assert.deepEqual(input().initialSelection, { start: 2, end: 2 });
  assert.equal(input().initialScroll, "start");
});

test("the app's window starts in the note it resumes, once, and nowhere else takes the keyboard", async t => {
  const db = await openFixture(join(dir, "resume"));
  setDb(db);
  db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, 'a', 'Walk'), (1, 'b', 'Other')", [], ["notes"]);
  db.run("INSERT INTO selections VALUES (1, 'a')", [], ["selections"]);
  t.mock.method(native, "publishCommands", () => {});
  const focus = t.mock.method(native, "focus", () => {});
  const trees = [];
  t.after(() => {
    trees.forEach(tree => act(() => tree.unmount()));
    db.raw.close();
  });
  const open = props => {
    act(() => {
      trees.push(create(createElement(Notes, { testID: "notes", ...props }), {
        createNodeMock: element => element.type === "input" && element.props.document ? element.props.value : null,
      }));
    });
    return trees.at(-1);
  };
  const focused = () => focus.mock.calls.map(call => call.arguments[0]);
  const writes = () => db.raw.all("SELECT total_changes() AS count")[0].count;

  open({});
  assert.deepEqual(focused(), []);

  const before = writes();
  const app = open({ isAppWindow: true });
  assert.deepEqual(focused(), ["Walk"]);
  assert.equal(writes(), before);
  // Choosing in the list, searching and a change from elsewhere leave the keyboard where it is.
  const select = id => act(() => app.root.findByType(List).props.onSelectionChange([id]));
  select("b");
  select("a");
  act(() => app.root.findByType(SearchField).props.onChange("Walk"));
  act(() => db.run("UPDATE notes SET document = 'Changed' WHERE note_id = 'a'", [], ["notes"]));
  assert.deepEqual(focused(), ["Walk"]);

  // A window with no note to resume takes nothing, and none that appears later.
  act(() => db.run("DELETE FROM selections", [], ["selections"]));
  const empty = open({ isAppWindow: true });
  act(() => empty.root.findByType(List).props.onSelectionChange(["b"]));
  assert.deepEqual(focused(), ["Walk"]);
});

test("the last window to report a move wins without rereading, revising or reviving a note", async t => {
  const db = await openFixture(join(dir, "windows"));
  const [one, two] = observe(t, db, [1, 1]);
  act(one[0].create);
  act(() => one.at(-1).change("First\n" + "A long line\n".repeat(10000)));
  const { note, keepPlace } = one.at(-1);
  const latest = { selection: { start: 50, end: 60 }, top: { at: 30, into: -0.125 } };
  const before = db.stats.queryRuns;
  act(() => {
    keepPlace({ selection: { start: 2, end: 2 } });
    two.at(-1).keepPlace(latest);
    keepPlace({ selection: { start: 6, end: 1 } });
  });
  assert.equal(db.stats.queryRuns, before);
  assert.equal(one.at(-1).note, note);
  assert.equal(two.at(-1).place, undefined);
  act(one.at(-1).create);
  const other = one.at(-1).note.noteId;
  act(() => one.at(-1).select(note.noteId));
  assert.deepEqual(one.at(-1).place, latest);
  assert.deepEqual(one.at(-1).note, note);
  act(() => one.at(-1).select(other));
  act(() => keepPlace({ selection: { start: 1, end: 2 } }));
  assert.equal(db.get("SELECT note_id FROM places").note_id, note.noteId);
  act(() => db.run("DELETE FROM notes WHERE note_id = ?", [note.noteId], ["notes", "places"]));
  act(() => keepPlace(latest));
  assert.equal(db.get("SELECT 1 FROM places"), undefined);
  assert.equal(one.at(-1).note.noteId, other);
  assert.equal(one.at(-1).failure, undefined);
});

test("damaged or refused places leave reading, saving and Retry available", async t => {
  const db = await openFixture(join(dir, "damaged-place"));
  const [seen] = observe(t, db);
  const current = () => seen.at(-1);
  act(current().create);
  act(() => current().change("Original"));
  const first = current().note.noteId;
  act(current().create);
  const other = current().note.noteId;
  for (const place of ["{", "null", '{"selection":{"start":3,"end":1}}',
    '{"selection":{"start":0,"end":1},"top":{"at":-1,"into":0}}']) {
    db.run("INSERT OR REPLACE INTO places VALUES (1, ?, ?)", [first, place], ["places"]);
    act(() => current().select(first));
    assert.equal(current().place, undefined);
    assert.equal(current().note.document, "Original");
    act(() => current().select(other));
  }
  db.raw.exec("DROP TABLE places");
  act(() => current().select(first));
  assert.equal(current().place, undefined);
  const move = () => current().keepPlace({ selection: { start: 2, end: 3 } });
  act(move);
  act(() => current().change("Saved"));
  assert.equal(current().failure, undefined);
  assert.equal(current().note.document, "Saved");
  db.raw.exec("CREATE TABLE places (other TEXT); INSERT INTO places VALUES ('kept')");
  prepareLibrary(db);
  db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
  act(() => current().change("Draft"));
  act(move);
  assert.equal(db.get("SELECT other FROM places").other, "kept");
  assert.equal(current().failure, "save");
  assert.equal(current().note.document, "Draft");
  db.raw.exec("DROP TRIGGER deny");
  act(current().retry);
  assert.equal(current().failure, undefined);
  assert.equal(current().notes.find(row => row.noteId === first).document, "Draft");
});

test("a failed selection rolls back creation, and a locked edit stays visible for retry", async t => {
  const home = join(dir, "locked");
  const db = await openFixture(home);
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

  const lock = await LiveDb.open(join(home, "apps", APP, "data", "notes.sqlite"));
  try {
    lock.raw.exec("BEGIN IMMEDIATE");
    act(() => current().change("Held title"));
    act(() => current().change("Held title\nHeld body"));
    assert.equal(current().failure, "save");
    assert.equal(current().note.document, "Held title\nHeld body");
    assert.equal(current().notes[0].document, "");
    assert.equal(db.stats.publishes, before);
  } finally {
    lock.raw.close();
  }
  act(current().create);
  assert.equal(current().note.noteId, original.noteId);
  act(current().retry);
  assert.equal(current().failure, undefined);
  assert.equal(current().notes[0].document, "Held title\nHeld body");
  assert.equal(current().note.revision, 1);
});

for (const action of ["retry", "edit"]) {
  test(`a rejected draft cannot overwrite a reused note on ${action}`, async t => {
    const home = join(dir, `reused-${action}`);
    const db = await openFixture(home);
    const [local, peer] = observe(t, db, [LOCAL_LIBRARY, LOCAL_LIBRARY]);
    const current = () => local.at(-1);
    act(current().create);
    act(() => current().change("Tasks\n- [ ] A walk\n"));
    const original = current().note;
    const lock = await LiveDb.open(join(home, "apps", APP, "data", "notes.sqlite"));
    try {
      lock.raw.exec("BEGIN IMMEDIATE");
      act(() => current().change("Draft"));
      act(() => current().change("Draft\n- [x] My text\n"));
      assert.equal(current().failure, "save");
    } finally {
      lock.raw.close();
    }

    // The peer checks a box without changing the words, key or revision.
    const document = "Tasks\n- [x] A walk\n";
    act(() => db.run("UPDATE notes SET document = ?", [document], ["notes"]));
    assert.deepEqual({ ...peer.at(-1).note }, { ...original, document });
    const retry = current().retry;
    act(() => action === "retry" ? retry() : current().change("Draft\n- [ ] Later text\n\n"));
    assert.equal(current().failure, "conflict");
    assert.deepEqual({ ...peer.at(-1).note }, { ...original, document });
    act(retry);
    assert.equal(current().notes.length, 1);
    const copy = current().retry;
    act(() => { copy(); copy(); });
    assert.equal(current().failure, undefined);
    assert.deepEqual(current().notes.map(row => row.document), [
      action === "retry" ? "Draft\n- [x] My text\n" : "Draft\n- [ ] Later text\n\n", document,
    ]);
  });
}

test("an edit from a stale render cannot clear a checkbox at the same revision", async t => {
  const db = await openFixture(join(dir, "stale-checklist"));
  const [seen] = observe(t, db);
  act(seen[0].create);
  act(() => seen.at(-1).change("Packing\n- [ ] A tent"));
  const stale = seen.at(-1);
  const checked = "Packing\n- [x] A tent";
  act(() => db.run("UPDATE notes SET document = ?", [checked], ["notes"]));
  act(() => stale.change("Packing\n- [ ] A tent\n- A lamp"));
  assert.equal(seen.at(-1).failure, "conflict");
  assert.equal(db.get("SELECT document FROM notes").document, checked);
});

test("a conflicting revision can be kept as a copy without replacing the newer text", async t => {
  const db = await openFixture(join(dir, "conflict"));
  const [seen] = observe(t, db);
  act(seen[0].create);
  const editor = seen.at(-1);
  act(() => db.run("UPDATE notes SET document = 'Newer', revision = 1", [], ["notes"]));
  act(() => editor.change("My edit"));
  assert.equal(seen.at(-1).failure, "conflict");
  assert.equal(seen.at(-1).note.document, "My edit");
  act(seen.at(-1).retry);
  assert.equal(seen.at(-1).failure, undefined);
  assert.equal(seen.at(-1).note.document, "My edit");
  assert.deepEqual(seen.at(-1).notes.map(row => row.document), ["My edit", "Newer"]);
});

test("a peer's selection leaves the rejected note editable until it can be copied", async t => {
  const home = join(dir, "selection-conflict");
  await t.test("edit and recover", async t => {
    const db = await openFixture(home);
    db.raw.exec(`
      INSERT INTO libraries VALUES (2, 'fixture');
      INSERT INTO notes (library_id, note_id, document) VALUES
        (1, 'a', 'A\nOriginal'), (1, 'b', 'B\nOther'), (2, 'a', 'A\nSeparate');
      INSERT INTO selections VALUES (1, 'a'), (2, 'a');
      CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END;
    `);
    const [local, peer, other] = observe(t, db, [LOCAL_LIBRARY, LOCAL_LIBRARY, 2]);
    const current = () => local.at(-1);
    act(() => current().change("Draft"));
    assert.equal(current().failure, "save");
    db.raw.exec("DROP TRIGGER deny");
    act(() => peer.at(-1).select("b"));
    const retry = current().retry;
    act(retry);
    assert.equal(current().failure, "conflict");
    act(() => peer.at(-1).select("a"));
    act(retry);
    assert.equal(current().failure, "conflict");
    assert.equal(peer.at(-1).note.document, "A\nOriginal");
    act(() => peer.at(-1).select("b"));
    const stale = current().retry;
    act(() => {
      current().change("New title");
      current().change("New title\nNew body");
    });
    act(() => current().change("New title\nLatest"));
    act(stale);
    assert.equal(current().failure, "conflict");
    assert.equal(current().note.document, "New title\nLatest");
    assert.equal(peer.at(-1).note.noteId, "b");
    assert.equal(other.at(-1).note.document, "A\nSeparate");

    db.raw.exec("CREATE TEMP TRIGGER fail BEFORE UPDATE ON selections BEGIN SELECT RAISE(ABORT, 'blocked'); END");
    act(current().retry);
    assert.equal(current().failure, "conflict");
    assert.equal(current().notes.length, 2);
    assert.equal(peer.at(-1).note.noteId, "b");
    db.raw.exec("DROP TRIGGER fail");
    const copy = current().retry;
    act(() => { copy(); copy(); });
    assert.equal(current().failure, undefined);
    assert.equal(current().note.document, "New title\nLatest");
    assert.equal(current().notes.length, 3);
    assert.equal(current().note, peer.at(-1).note);
    act(() => current().select("b"));
    act(copy);
    assert.equal(current().note.noteId, "b");
  });
  const reopened = await openFixture(home);
  const [local, other] = observe(t, reopened, [LOCAL_LIBRARY, 2]);
  assert.equal(local[0].note.noteId, "b");
  assert.deepEqual(local[0].notes.map(row => row.document), [
    "New title\nLatest", "B\nOther", "A\nOriginal",
  ]);
  assert.equal(other[0].note.document, "A\nSeparate");
});

test("a changed revision keeps the latest conflict draft and an old action cannot discard the next one", async t => {
  const db = await openFixture(join(dir, "latest"));
  const [local, peer] = observe(t, db, [LOCAL_LIBRARY, LOCAL_LIBRARY]);
  const current = () => local.at(-1);
  act(current().create);
  const original = current();
  act(() => peer.at(-1).change("Newer"));
  act(() => original.change("Draft"));
  assert.equal(current().failure, "conflict");
  act(peer.at(-1).create);
  act(() => {
    current().change("Copy");
    current().change("Copy\nFinal");
  });
  const copy = current().retry;
  act(copy);
  assert.equal(current().note.document, "Copy\nFinal");
  db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
  act(() => current().change("Later"));
  act(copy);
  assert.equal(current().failure, "save");
  assert.equal(current().note.document, "Later");
  db.raw.exec("DROP TRIGGER deny");
  const retry = current().retry;
  act(() => { retry(); retry(); });
  assert.equal(current().note.revision, 1);
  assert.deepEqual(current().notes.map(row => row.document), ["Later", "", "Newer"]);
});

test("a closed reader cannot edit or save a copy into a peer's open library", async t => {
  const db = await openFixture(join(dir, "closed"));
  const [peer] = observe(t, db);
  act(peer[0].create);
  let reader, local;
  function Reader() {
    local = useNotes(LOCAL_LIBRARY);
    return null;
  }
  act(() => { reader = create(createElement(Reader)); });
  const original = local;
  act(() => peer.at(-1).change("Saved"));
  const lateEdit = local.change;
  act(() => original.change("Draft"));
  assert.equal(local.failure, "conflict");
  const copy = local.retry;
  act(() => reader.unmount());
  act(() => lateEdit("Late"));
  act(copy);
  assert.equal(peer.at(-1).notes.length, 1);
  assert.equal(peer.at(-1).note.document, "Saved");
});

test("Quit during a write sees the edit, and success clears only its own reservation", async t => {
  const db = await openFixture(join(dir, "during-write"));
  const questions = [];
  let work;
  const report = trackDrafts(value => { work = value; return true; }, next => questions.push(next));
  const [first, second] = observe(t, db, [LOCAL_LIBRARY, LOCAL_LIBRARY], report);
  act(first[0].create);
  const atWrite = [];
  const run = db.raw.run;
  db.raw.run = (sql, ...params) => {
    atWrite.push(work);
    return run(sql, ...params);
  };

  act(() => first.at(-1).change("Private title"));
  assert.equal(atWrite[0]?.summary, "1 unsaved draft");
  assert.equal(work, undefined);
  atWrite[0].onQuitRequest();
  assert.equal(questions.length, 0);

  db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'private'); END");
  act(() => first.at(-1).change("Rejected"));
  assert.equal(atWrite[1]?.summary, "1 unsaved draft");
  assert.equal(work, atWrite[1]);
  work.onQuitRequest();
  db.raw.exec("DROP TRIGGER deny");
  act(() => second.at(-1).change("Saved"));
  assert.equal(atWrite[2]?.summary, "2 unsaved drafts");
  assert.equal(work.summary, "1 unsaved draft");
  assert.deepEqual(questions.map(question => question.count), [1]);
  assert.equal(first.at(-1).note.document, "Rejected");
  assert.equal(second.at(-1).note.document, "Saved");
});

for (const action of ["edit", "retry", "copy"]) {
  test(`accepted Quit refuses ${action} without losing an older draft`, async t => {
    const db = await openFixture(join(dir, "quitting-" + action));
    let isQuitting = false;
    const attempts = [];
    const report = trackDrafts(value => {
      attempts.push(value?.summary);
      return !isQuitting || !value;
    }, () => {});
    const [reader] = observe(t, db, [LOCAL_LIBRARY], report);
    const current = () => reader.at(-1);
    act(current().create);
    if (action === "retry") {
      db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
      act(() => current().change("Keep"));
      db.raw.exec("DROP TRIGGER deny");
      assert.equal(current().failure, "save");
    } else if (action === "copy") {
      const old = current();
      act(() => db.run("UPDATE notes SET document = 'Newer', revision = 1", [], ["notes"]));
      act(() => old.change("Keep"));
      assert.equal(current().failure, "conflict");
    }

    isQuitting = true;
    const held = current();
    const before = db.stats.publishes;
    act(() => action === "edit" ? held.change("Too late") : held.retry());
    assert.equal(current(), held);
    assert.equal(db.stats.publishes, before);
    assert.equal(current().note.document, action === "edit" ? "" : "Keep");
    assert.deepEqual(attempts, action === "edit" ? ["1 unsaved draft"] : ["1 unsaved draft", "1 unsaved draft"]);
  });
}

test("a failed work notification does not prevent a writable edit", async t => {
  const db = await openFixture(join(dir, "notification"));
  let attempts = 0;
  const report = trackDrafts(value => {
    if (value) {
      attempts++;
      throw new Error("host unavailable");
    }
    return true;
  }, () => {});
  const [reader] = observe(t, db, [LOCAL_LIBRARY], report);
  act(reader[0].create);
  act(() => reader.at(-1).change("Writable"));
  assert.equal(attempts, 1);
  assert.equal(reader.at(-1).failure, undefined);
  assert.equal(reader.at(-1).note.revision, 1);
  assert.equal(db.get("SELECT document FROM notes").document, "Writable");
});

test("a rejected draft holds Quit before render, through edits and until Retry succeeds", async t => {
  const db = await openFixture(join(dir, "quit"));
  const work = [];
  const questions = [];
  const report = trackDrafts(value => { work.push(value); return true; }, value => questions.push(value));
  const [seen] = observe(t, db, [LOCAL_LIBRARY], report);
  const current = () => seen.at(-1);
  act(current().create);
  assert.equal(work.length, 0);
  act(() => current().change("Saved"));
  assert.deepEqual(work.map(entry => entry?.summary), ["1 unsaved draft", undefined]);
  work.length = 0;

  db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'private'); END");
  const before = current();
  act(() => {
    before.change("Private title");
    assert.equal(current(), before);
    assert.equal(work[0].summary, "1 unsaved draft");
    work[0].onQuitRequest();
    work[0].onQuitRequest();
  });
  assert.equal(questions.length, 1);
  const first = questions[0];
  first.cancel();
  assert.equal(questions.at(-1), undefined);
  work[0].onQuitRequest();
  first.cancel();
  assert.equal(questions.at(-1).count, 1);

  act(() => current().change("Private title\nLater text"));
  act(current().retry);
  assert.equal(current().failure, "save");
  assert.equal(questions.length, 3);
  assert.equal(work.length, 3);
  db.raw.exec("DROP TRIGGER deny");
  act(current().retry);
  assert.equal(current().failure, undefined);
  assert.equal(current().note.document, "Private title\nLater text");
  assert.deepEqual(work.map(entry => entry?.summary), [
    "1 unsaved draft", "1 unsaved draft", "1 unsaved draft", "1 unsaved draft", undefined,
  ]);
  assert.equal(questions.at(-1), undefined);
  work[0].onQuitRequest();
  assert.equal(questions.length, 4);
});

test("a clean reader closing and a failed copy leave the other drafts protected", async t => {
  const db = await openFixture(join(dir, "quit-conflict"));
  const work = [];
  const questions = [];
  const report = trackDrafts(value => { work.push(value); return true; }, value => questions.push(value));
  const [left, right] = observe(t, db, [LOCAL_LIBRARY, LOCAL_LIBRARY], report);
  act(left[0].create);
  db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
  act(() => left.at(-1).change("First"));
  work[0].onQuitRequest();
  act(() => right.at(-1).change("Second"));
  assert.equal(questions.at(-1).count, 2);
  questions[0].cancel();
  assert.equal(questions.at(-1).count, 2);
  function CleanReader() {
    useNotes(LOCAL_LIBRARY, false, report);
    return null;
  }
  let tree;
  act(() => { tree = create(createElement(CleanReader)); });
  act(() => tree.unmount());
  assert.equal(work.length, 2);

  db.raw.exec("DROP TRIGGER deny");
  act(right.at(-1).retry);
  assert.equal(questions.at(-1).count, 1);
  act(left.at(-1).retry);
  assert.equal(left.at(-1).failure, "conflict");
  db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON selections BEGIN SELECT RAISE(ABORT, 'blocked'); END");
  const copy = left.at(-1).retry;
  act(copy);
  assert.equal(left.at(-1).notes.length, 1);
  assert.equal(questions.at(-1).count, 1);
  assert.equal(work.length, 6);
  db.raw.exec("DROP TRIGGER deny");
  act(() => { copy(); copy(); });
  assert.deepEqual(left.at(-1).notes.map(row => row.document), ["First", "Second"]);
  assert.deepEqual(work.map(entry => entry?.summary), [
    "1 unsaved draft", "2 unsaved drafts", "2 unsaved drafts", "1 unsaved draft",
    "1 unsaved draft", "1 unsaved draft", "1 unsaved draft", undefined,
  ]);
  assert.deepEqual(questions.map(question => question?.count), [1, 2, 1, undefined]);
});

test("a missed work update never changes the outcome of a save", async t => {
  const db = await openFixture(join(dir, "missed"));
  const attempts = [];
  let clears = 0;
  const report = trackDrafts(work => {
    attempts.push(work);
    if (attempts.length === 1 || (!work && ++clears === 1)) {
      throw new Error("host unavailable");
    }
    return true;
  }, () => assert.fail("no pending question"));
  const [seen] = observe(t, db, [LOCAL_LIBRARY], report);
  act(seen[0].create);
  db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
  act(() => seen.at(-1).change("Rejected"));
  assert.equal(seen.at(-1).failure, "save");
  act(() => seen.at(-1).change("Latest"));
  db.raw.exec("DROP TRIGGER deny");
  act(seen.at(-1).retry);
  assert.equal(seen.at(-1).failure, undefined);
  attempts[1].onQuitRequest();
  assert.equal(seen.at(-1).note.document, "Latest");
  assert.deepEqual(attempts.map(work => work?.summary), [
    "1 unsaved draft", "1 unsaved draft", "1 unsaved draft", "1 unsaved draft", undefined, undefined,
  ]);
});

for (const reason of ["closed", "quit", "ended"]) {
  test(`a rejected edit gets one conditional final write only at session end (${reason})`, async t => {
    const db = await openFixture(join(dir, "last-" + reason));
    const counts = [];
    const report = trackDrafts(work => { counts.push(work?.summary); return true; }, () => assert.fail());
    const closing = new Set();
    const [seen] = observe(t, db, [LOCAL_LIBRARY], report, closing);
    act(seen[0].create);
    db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
    act(() => {
      const editor = seen.at(-1);
      editor.change("Title");
      editor.change("Title\n- [x] Body\n");
      db.raw.exec("DROP TRIGGER deny");
      for (const finish of closing) {
        finish(reason);
        finish(reason);
      }
    });
    const saved = db.get("SELECT document, revision FROM notes");
    assert.equal(saved.document, reason === "ended" ? "Title\n- [x] Body\n" : "");
    assert.equal(saved.revision, reason === "ended" ? 1 : 0);
    assert.deepEqual(counts, ["1 unsaved draft", "1 unsaved draft"]);
  });
}

test("session end skips competing drafts and a reused key but saves another library", async t => {
  const db = await openFixture(join(dir, "several"));
  db.raw.exec(`
    INSERT INTO libraries VALUES (2, 'local'), (3, 'local');
    INSERT INTO notes (library_id, note_id, document)
      SELECT library_id, 'a', 'Original' FROM libraries;
    INSERT INTO selections SELECT library_id, 'a' FROM libraries;
    CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END;
  `);
  const closing = new Set();
  const counts = [];
  const report = trackDrafts(work => { counts.push(work?.summary); return true; }, () => assert.fail());
  const readers = observe(t, db, [1, 1, 2, 3], report, closing);
  act(() => readers.forEach(([editor], i) => editor.change("Draft " + i)));
  db.raw.exec("DROP TRIGGER deny; UPDATE notes SET document = 'Replacement' WHERE library_id = 2");
  const run = db.raw.run;
  const attempts = [];
  db.raw.run = (sql, params) => {
    attempts.push(params[1]);
    return run(sql, params);
  };
  act(() => closing.forEach(end => end("ended")));
  assert.deepEqual(attempts, [2, 3]);
  assert.deepEqual(db.raw.all("SELECT document FROM notes ORDER BY library_id").map(row => row.document),
    ["Original", "Replacement", "Draft 3"]);
  assert.deepEqual(counts, ["1 unsaved draft", "2 unsaved drafts", "3 unsaved drafts", "4 unsaved drafts"]);
});

test("a refused final update is never retried, even if the writer becomes free", async t => {
  const db = await openFixture(join(dir, "last-refusal"));
  const report = trackDrafts(() => true, () => assert.fail());
  const closing = new Set();
  const [seen] = observe(t, db, [1], report, closing);
  act(seen[0].create);
  db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
  act(() => seen.at(-1).change("Draft"));
  const run = db.raw.run;
  let attempts = 0;
  db.raw.run = (...args) => { attempts++; return run(...args); };
  act(() => closing.forEach(end => end("ended")));
  db.raw.exec("DROP TRIGGER deny");
  act(() => closing.forEach(end => end("ended")));
  assert.equal(attempts, 1);
  assert.equal(db.get("SELECT document FROM notes").document, "");
});

test("Search reads past excerpts and keeps bounce on a short note and empty results", async t => {
  const db = await openFixture(join(dir, "search"));
  setDb(db);
  const title = "🌿".repeat(140);
  const first = "🌸".repeat(116);
  const document = title + "\n" + first + "\n- [x] SandWiches\n\\- [x] Literal\n";
  db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, 'sample', ?)", [document], ["notes"]);
  db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, 'other', 'Other')", [], ["notes"]);
  db.run("INSERT INTO selections VALUES (1, 'other')", [], ["selections"]);
  // Publishing commands is the only part of this render that needs a window.
  t.mock.method(native, "publishCommands", () => {});
  let tree;
  act(() => { tree = create(createElement(Notes, { isAppWindow: true, testID: "notes" })); });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  const list = () => tree.root.findByType(List).props;
  const editor = () => tree.root.findByType(DocumentEditor).props;
  const search = query => act(() => tree.root.findByType(SearchField).props.onChange(query));
  assert.equal(editor().value, "Other");
  assert.equal(editor().shouldBounce, true);
  assert.equal(list().shouldBounce, true);
  assert.equal(list().items[1].title, title);
  assert.equal(list().items[1].subtitle, first);
  search(" sandwiches ");
  assert.equal(list().items.length, 1);
  assert.equal(list().items[0].subtitle, first + " SandWiches - [x] Literal");
  search("Missing");
  assert.equal(list().items.length, 0);
  assert.equal(list().shouldBounce, true);
  search("- [x]");
  assert.equal(list().items.length, 1);
  search("- [x] SandWiches");
  assert.equal(list().items.length, 0);
  search("");
  act(() => list().onSelectionChange(["sample"]));
  assert.equal(editor().value, document);
});

test("Search finds a note whose accents are apart by typing it, and the other way round, in the language of now", async t => {
  const db = await openFixture(join(dir, "accents"));
  setDb(db);
  const insert = (id, document) => db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, ?, ?)", [id, document], ["notes"]);
  insert("apart", "Caf\u00e9\nBeans".normalize("NFD"));
  insert("composed", "Trip\nSend the r\u00e9sum\u00e9");
  insert("dotless", "KIRIK");
  db.run("INSERT INTO selections VALUES (1, 'dotless')", [], ["selections"]);
  t.mock.method(native, "publishCommands", () => {});
  let tree;
  act(() => { tree = create(createElement(Notes, { isAppWindow: true, testID: "notes" })); });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  const find = words => {
    act(() => tree.root.findByType(SearchField).props.onChange(words));
    return tree.root.findByType(List).props.items.map(item => item.id);
  };
  assert.deepEqual(find("caf\u00e9"), ["apart"]);
  assert.deepEqual(find("r\u00e9sum\u00e9".normalize("NFD")), ["composed"]);

  // Turkish lowers I to a dotless i: the rows follow a change of language while the app runs.
  assert.deepEqual(find("k\u0131r\u0131k"), []);
  const catalogs = join(dir, "catalogs");
  await mkdir(catalogs);
  await writeFile(join(catalogs, "tr.json"), JSON.stringify({ language: "tr", isDeclared: true, messages: {} }));
  assert.equal(setLanguage("tr", catalogs), "tr");
  t.after(() => setLanguage("en"));
  assert.deepEqual(find("k\u0131r\u0131k "), ["dotless"]);
});

test("the words of a note without a title or text follow a change of language while the window is open", async t => {
  const db = await openFixture(join(dir, "words"));
  setDb(db);
  db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, 'empty', '')", [], ["notes"]);
  db.run("INSERT INTO selections VALUES (1, 'empty')", [], ["selections"]);
  t.mock.method(native, "publishCommands", () => {});
  let tree;
  const window = () => createElement(Notes, { isAppWindow: true, testID: "notes" });
  act(() => { tree = create(window()); });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  const row = () => {
    const [first] = tree.root.find(node => node.type === "tlist").props.items;
    return [first.title, first.subtitle];
  };
  assert.deepEqual(row(), ["Untitled", "No additional text"]);
  const catalogs = join(dir, "words-catalogs");
  await mkdir(catalogs);
  await writeFile(join(catalogs, "de.json"), JSON.stringify({ language: "de", isDeclared: true, messages: {
    [messageId("Untitled")]: "Ohne Titel", [messageId("No additional text")]: "Kein weiterer Text",
  } }));
  assert.equal(setLanguage("de", catalogs), "de");
  t.after(() => setLanguage("en"));
  // Drawn again, as the renderer does after a change.
  act(() => tree.update(window()));
  assert.deepEqual(row(), ["Ohne Titel", "Kein weiterer Text"]);
});

test("a refused Close keeps the same editor mounted and editable through Retry", async t => {
  const db = await openFixture(join(dir, "close"));
  setDb(db);
  const original = "Trip\n- [ ] A map\n";
  db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, 'a', ?)", [original], ["notes"]);
  db.run("INSERT INTO selections VALUES (1, 'a')", [], ["selections"]);
  db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
  let work, tree;
  let refusals = 0;
  const report = trackDrafts(value => {
    work = value;
    return true;
  }, question => {
    if (question) {
      refusals++;
      question.cancel();
    }
  });
  t.mock.method(native, "publishCommands", () => {});
  let exits = 0;
  const request = () => {
    if (work) {
      work.onQuitRequest();
    } else {
      exits++;
    }
  };
  act(() => {
    tree = create(createElement(WindowActionsContext, { value: { close: request, quit: request } },
      createElement(Notes, { isAppWindow: true, testID: "notes", report })));
  });
  const { registry } = tree.root.findByType(CommandWindow).props;
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  const editor = tree.root.findByType(DocumentEditor);
  const draft = "Trip\n- [x] A map\n";
  act(() => {
    editor.props.onChange(draft);
    assert.equal(work.summary, "1 unsaved draft");
    assert.equal(registry.invoke(CloseWindow), true);
  });
  assert.equal(editor.props.value, draft);
  const retry = () => tree.root.findByType(Button).props.onPress;
  const stale = retry();
  const latest = draft + "- [ ] Tickets\n\n";
  act(() => editor.props.onChange(latest));
  assert.equal(registry.invoke(Quit), true);
  assert.equal(refusals, 2);
  assert.equal(exits, 0);
  assert.equal(editor.props.value, latest);
  assert.equal(db.get("SELECT document FROM notes").document, original);
  db.raw.exec("DROP TRIGGER deny");
  act(stale);
  assert.equal(db.get("SELECT document FROM notes").document, original);
  act(retry());
  assert.equal(work, undefined);
  assert.equal(tree.root.findAllByType(Button).length, 0);
  assert.equal(tree.root.findByType(DocumentEditor), editor);
  assert.equal(editor.props.value, latest);
  assert.equal(db.get("SELECT document FROM notes").document, latest);
  assert.equal(exits, 0);
  assert.equal(registry.invoke(CloseWindow), true);
  assert.equal(exits, 1);
});

test("old and unrecognized libraries keep their text, schema and previous backup", async () => {
  const home = join(dir, "old");
  const data = join(home, "apps", APP, "data");
  await mkdir(data, { recursive: true });
  const file = join(data, "notes.sqlite");
  const kept = file + ".before-change";
  await writeFile(kept, "previous backup");
  const title = "Two\nlines";
  const body = "- [x] Literal\n\\- A dash\n\n";
  let db = await LiveDb.open(file);
  db.raw.exec("CREATE TABLE notes (title TEXT, body TEXT)");
  db.run("INSERT INTO notes VALUES (?, ?)", [title, body], ["notes"]);
  for (const version of [0, 1, 2, 3]) {
    db.raw.exec(`PRAGMA user_version = ${version}`);
    db.raw.close();
    await assert.rejects(openFixture(home), /Unsupported Notes database/);
    assert.equal(await readFile(kept, "utf8"), "previous backup");
    db = await LiveDb.open(file);
    assert.equal(db.get("PRAGMA user_version").user_version, version);
    assert.equal(db.get("PRAGMA application_id").application_id, 0);
    assert.deepEqual(db.raw.all("SELECT * FROM notes").map(row => [row.title, row.body]), [[title, body]]);
    assert.deepEqual(db.raw.all("SELECT name FROM sqlite_schema").map(row => row.name), ["notes"]);
  }
  db.raw.close();
});

test("adding positions keeps version 3, both libraries and the previous backup", async t => {
  const data = join(dir, "positions");
  await mkdir(data);
  const file = join(data, "notes.sqlite");
  const kept = file + ".before-change";
  const db = await openNotesDb(data);
  db.raw.exec(`
    DROP TABLE places;
    INSERT INTO libraries VALUES (2, 'fixture');
    INSERT INTO notes (library_id, note_id, document, revision)
      VALUES (1, 'a', 'Title\n- [x] Item\n\n', 5), (2, 'a', 'Other title', 7);
    INSERT INTO selections VALUES (1, 'a'), (2, 'a');
  `);
  db.raw.close();
  await copyFile(file, kept);
  const before = await readFile(kept);

  const withPlaces = await openNotesDb(data);
  const rows = "SELECT * FROM notes JOIN selections USING (library_id, note_id) ORDER BY library_id";
  assert.deepEqual(withPlaces.raw.all(rows).map(row => [row.document, row.revision]),
    [["Title\n- [x] Item\n\n", 5], ["Other title", 7]]);
  const place = { selection: { start: 2, end: 4 } };
  withPlaces.run("INSERT INTO places VALUES (1, 'a', ?)", [JSON.stringify(place)], ["places"]);
  withPlaces.raw.close();

  const reopened = await LiveDb.open(file, { newestVersion: 3, shapeVersion: 0 });
  assert.equal(reopened.get("PRAGMA user_version").user_version, 3);
  reopened.run("UPDATE notes SET document = 'Later edit', revision = revision + 1 WHERE library_id = 1", [], ["notes"]);
  reopened.raw.close();
  const [left, right] = observe(t, await openNotesDb(data), [1, 2]);
  assert.equal(left[0].note.document, "Later edit");
  assert.equal(left[0].note.revision, 6);
  assert.deepEqual(left[0].place, place);
  assert.equal(right[0].note.document, "Other title");
  assert.equal(right[0].place, undefined);
  assert.deepEqual(await readFile(kept), before);
});

test("an interrupted positions table rolls back without blocking edits or the next open", async t => {
  const db = await LiveDb.open(join(dir, "interrupted.sqlite"));
  const execute = db.raw.exec;
  db.raw.exec = sql => {
    execute(sql);
    if (sql.includes("CREATE TABLE IF NOT EXISTS places")) {
      throw new Error("interrupted");
    }
  };
  prepareLibrary(db);
  db.raw.exec = execute;
  assert.equal(db.get("PRAGMA user_version").user_version, 3);
  assert.equal(db.get("SELECT name FROM sqlite_schema WHERE name = 'places'"), undefined);
  const [seen] = observe(t, db);
  act(seen[0].create);
  act(() => seen.at(-1).change("Still saved"));
  assert.equal(db.get("SELECT document FROM notes").document, "Still saved");
  prepareLibrary(db);
  assert.equal(db.get("SELECT count(*) AS count FROM places").count, 0);
});

test("a newer library and its readable backup are both left byte for byte", async () => {
  const data = join(dir, "newer");
  await mkdir(data);
  const file = join(data, "notes.sqlite");
  const kept = file + ".before-change";
  const original = await openNotesDb(data);
  original.raw.close();
  await copyFile(file, kept);
  const newer = await LiveDb.open(file);
  newer.raw.exec(`
    PRAGMA journal_mode = DELETE;
    INSERT INTO notes (library_id, note_id, document) VALUES (1, 'a', 'Newer edit');
    PRAGMA user_version = 4;
  `);
  newer.raw.close();
  const snapshot = async () => Promise.all((await readdir(data)).sort().map(async name =>
    [name, await readFile(join(data, name))]));
  const before = await snapshot();
  assert.deepEqual(await openNotesDb(data), {
    reason: "newer", found: 4, newest: 3, kept: { path: kept, version: 3 },
  });
  assert.deepEqual(await snapshot(), before);
});

test("a refused backup returns noRoom without opening or initializing a library", async t => {
  const data = join(dir, "no-room");
  await mkdir(data);
  const refusal = { reason: "noRoom", found: 2, newest: 3 };
  const open = t.mock.method(LiveDb, "open", async () => refusal);
  assert.equal(await openNotesDb(data), refusal);
  assert.equal(open.mock.callCount(), 1);
  assert.deepEqual(open.mock.calls[0].arguments, [
    join(data, "notes.sqlite"), { newestVersion: 3, shapeVersion: 0 },
  ]);
  assert.deepEqual(await readdir(data), []);
});

test("only a blank library is initialized, and its format marker must match on reopen", async t => {
  const db = await LiveDb.open(join(dir, "schema.sqlite"));
  t.after(() => db.raw.close());
  db.raw.exec("PRAGMA application_id = 123");
  assert.throws(() => prepareLibrary(db), /Unsupported/);
  assert.equal(db.get("SELECT 1 FROM sqlite_schema"), undefined);
  db.raw.exec("PRAGMA application_id = 0");
  prepareLibrary(db);
  prepareLibrary(db);
  assert.equal(db.get("PRAGMA user_version").user_version, 3);
  assert.equal(db.get("PRAGMA application_id").application_id, 0x4e4f5445);
  const doc = "Title\n- [x] Task\n";
  db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, 'a', ?)", [doc], ["notes"]);
  db.raw.exec("PRAGMA application_id = 123");
  assert.throws(() => prepareLibrary(db), /Unsupported/);
  assert.equal(db.get("SELECT document FROM notes").document, doc);
});

test("Find gives the search field the keyboard with its words selected, and what was typed in the note stays", async t => {
  const db = await openFixture(join(dir, "find"));
  setDb(db);
  db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, 'a', 'Walk')", [], ["notes"]);
  db.run("INSERT INTO selections VALUES (1, 'a')", [], ["selections"]);
  t.mock.method(native, "publishCommands", () => {});
  const asked = [];
  // Whether the field's words are selected is what typing goes by.
  let isSelected = false;
  t.mock.method(native, "focus", node => asked.push(["focus", node.testID]));
  t.mock.method(native, "edit", (node, edit) => { isSelected = edit === "selectAll"; asked.push([edit, node.testID]); });
  let tree;
  act(() => {
    tree = create(createElement(Notes, { isAppWindow: true, testID: "notes" }), {
      createNodeMock: element => element.type === "input" ? { testID: element.props.testID } : null,
    });
  });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  const { registry } = tree.root.findByType(CommandWindow).props;
  const key = () => {
    let took;
    act(() => { took = registry.key({ key: "f", shift: false, cmd: true, ctrl: registry.platform !== "mac", alt: false, repeat: false }); });
    return took;
  };
  const search = () => tree.root.find(node => node.type === "input" && node.props.testID === "notes-toolbar-search").props;
  const editor = () => tree.root.find(node => node.type === "input" && node.props.document).props;
  const type = text => act(() => {
    search().onChangeText(isSelected ? text : search().value + text);
    isSelected = false;
  });

  assert.deepEqual(registry.resolveMenuBar().map(menu => String(menu.title)), ["Notes", "File", "Edit", "Format", "View"]);
  assert.equal(registry.resolveMenuBar()[2].items.find(item => item.id === "edit.find").shortcut, "Mod+F");
  act(() => editor().onChangeText("Walk\nBring water"));
  type("walk");
  // From the list or the note, and from the search field itself.
  for (const [isInField, words] of [[false, "water"], [true, "bring"]]) {
    act(() => registry.setField(isInField ? { can: ["selectAll"], edit: () => {} } : undefined));
    asked.length = 0;
    assert.equal(key(), true);
    assert.deepEqual(asked, [["focus", "notes-toolbar-search"], ["selectAll", "notes-toolbar-search"]]);
    type(words);
    assert.equal(search().value, words);
  }
  assert.equal(editor().value, "Walk\nBring water");
  assert.equal(db.get("SELECT document FROM notes").document, "Walk\nBring water");

  // With the list hidden the field is still in the toolbar, and typing in it brings the list back.
  act(() => tree.root.find(node => typeof node.type === "string" && node.props.testID === "notes-toolbar-toggle").props.onPress());
  assert.equal(tree.root.findAllByType(List).length, 0);
  assert.equal(key(), true);
  type("walk");
  assert.equal(tree.root.findAllByType(List).length, 1);
});

// The note list and the checklist (T3165), under both choices of shortcut key: Command, and Control.
for (const platform of ["mac", "other"]) {
  test(`Command or Control (${platform}): the list is hidden and shown, and the note's lines become a checklist`, async t => {
    const db = await openFixture(join(dir, `view-${platform}`));
    setDb(db);
    db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, 'a', 'Walk')", [], ["notes"]);
    db.run("INSERT INTO selections VALUES (1, 'a')", [], ["selections"]);
    t.mock.getter(CommandRegistry.prototype, "platform", () => platform);
    t.mock.method(native, "publishCommands", () => {});
    const asked = [];
    // No window behind a test's renderer: what is asked of the editor is kept.
    t.mock.method(native, "focus", () => {});
    t.mock.method(native, "edit", (node, edit) => asked.push([edit, node.testID]));
    let tree;
    act(() => {
      tree = create(createElement(Notes, { isAppWindow: true, testID: "notes" }), {
        createNodeMock: element => element.type === "input" ? { testID: element.props.testID } : null,
      });
    });
    t.after(() => {
      act(() => tree.unmount());
      db.raw.close();
    });
    const { registry } = tree.root.findByType(CommandWindow).props;
    const menu = title => registry.resolveMenuBar().find(m => String(m.title) === title).items
      .map(i => [String(i.title), i.shortcut, i.isEnabled]);
    const key = (name, more) => {
      let took;
      act(() => { took = registry.key({ key: name, shift: false, cmd: true, ctrl: platform === "other", alt: false, repeat: false, ...more }); });
      return took;
    };
    // Control-Command-S with Command chosen, Control-Option-S with Control.
    const [stroke, held] = platform === "mac" ? ["Ctrl+Mod+S", { ctrl: true }] : ["Alt+Mod+S", { alt: true }];
    assert.deepEqual(menu("View"), [["Hide Note List", stroke, true]]);
    assert.deepEqual(menu("Format"), [["Checklist", "Shift+Mod+L", true]]);
    // With the keyboard in the search field too: neither stroke is a field's.
    for (const isInField of [false, true]) {
      act(() => registry.setField(isInField ? { can: ["selectAll"], edit: () => {} } : undefined));
      assert.equal(key("s", held), true);
      assert.equal(tree.root.findAllByType(List).length, 0);
      assert.deepEqual(menu("View"), [["Show Note List", stroke, true]]);
      assert.equal(key("s", held), true);
      assert.equal(tree.root.findAllByType(List).length, 1);
      asked.length = 0;
      assert.equal(key("l", { shift: true }), true);
      assert.deepEqual(asked, [["taskList", "notes-editor"]]);
    }
  });
}

test("with no note open, Checklist is off", async t => {
  const db = await openFixture(join(dir, "no-note"));
  setDb(db);
  t.mock.method(native, "publishCommands", () => {});
  let tree;
  act(() => { tree = create(createElement(Notes, { isAppWindow: true, testID: "notes" })); });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  const { registry } = tree.root.findByType(CommandWindow).props;
  assert.equal(registry.resolveMenuBar().find(m => String(m.title) === "Format").items[0].isEnabled, false);
  assert.equal(registry.key({ key: "l", shift: true, cmd: true, ctrl: registry.platform !== "mac", alt: false, repeat: false }), false);
});

// Typed text waits for a pause before it is written (T3099). The checks below
// hold the clock and move it themselves.
const EXCERPT = "A line that the list shows, and that goes on well past its excerpt. ".repeat(3);
const LONG = "Walk\n" + EXCERPT + "\nThe end";

async function typing(t, name, props = {}) {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"] });
  // The clock that only goes on, moved with the timers.
  const passed = Date.now.bind(Date);
  t.mock.method(performance, "now", () => passed());
  const db = await openFixture(join(dir, name));
  setDb(db);
  db.run("INSERT INTO notes (library_id, note_id, document) VALUES (1, 'b', 'Other'), (1, 'a', ?)", [LONG], ["notes"]);
  db.run("INSERT INTO selections VALUES (1, 'a')", [], ["selections"]);
  t.mock.method(native, "publishCommands", () => {});
  const blur = new Set();
  const closing = new Set();
  const work = [];
  const questions = [];
  let quits = 0;
  const report = trackDrafts(value => { work.push(value); return true; }, value => questions.push(value), () => quits++);
  const actions = { close: () => work.at(-1)?.onQuitRequest(), quit: () => work.at(-1)?.onQuitRequest() };
  let tree;
  act(() => {
    tree = create(createElement(WindowActionsContext, { value: actions },
      createElement(Notes, { isAppWindow: true, testID: "notes", report, ...props })));
  });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  const editor = () => tree.root.findByType(DocumentEditor).props;
  const list = () => tree.root.findByType(List).props;
  const type = text => act(() => editor().onChange(text));
  const wait = ms => act(() => t.mock.timers.tick(ms));
  const saved = (id = "a") => db.get("SELECT document FROM notes WHERE note_id = ?", [id]).document;
  const writes = () => db.get("SELECT sum(revision) AS n FROM notes").n;
  return {
    db, tree, editor, list, type, wait, saved, writes, work, questions, blur, closing,
    quits: () => quits,
    deny: () => db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END"),
  };
}

test("a save that comes late never puts older text into the editor", async t => {
  const { editor, type, wait, saved, writes } = await typing(t, "late");
  let text = LONG;
  const shown = [];
  // Keys a tenth of a second apart, across two writes, then pauses just before
  // and at the moment a write comes due.
  for (const pause of [...Array(45).fill(100), 399, 1, 400, 100]) {
    text += "x";
    type(text);
    shown.push(editor().value === text);
    wait(pause);
    shown.push(editor().value === text);
  }
  assert.ok(shown.every(Boolean));
  wait(400);
  assert.equal(saved(), text);
  // 49 keys, four writes.
  assert.equal(writes(), 4);
});

test("text is written after a pause, and at the latest two seconds after its first key", async t => {
  const { type, wait, saved, writes } = await typing(t, "pause");
  type(LONG + "a");
  wait(399);
  assert.equal(saved(), LONG);
  wait(1);
  assert.equal(saved(), LONG + "a");
  let text = LONG + "a";
  for (let i = 0; i < 19; i++) {
    type(text += "b");
    wait(100);
  }
  assert.equal(writes(), 1);
  type(text += "c");
  wait(100);
  assert.equal(writes(), 2);
  assert.equal(saved(), text);
});

test("a key past the excerpt leaves the list as it was; a title shows at once, unwritten", async t => {
  const { tree, list, type, writes } = await typing(t, "list");
  const items = list().items;
  const element = tree.root.findByType(List);
  const props = element.props;
  type(LONG + " and more");
  assert.equal(list(), props);
  assert.equal(list().items, items);
  type("Walks\n" + EXCERPT + "\nThe end");
  assert.equal(list().items[0].title, "Walks");
  assert.equal(writes(), 0);
});

for (const [name, act_] of [
  ["another note", ({ list }) => list().onSelectionChange(["b"])],
  ["a new note", ({ tree }) => tree.root.findByProps({ testID: "notes-toolbar-new" }).props.onPress()],
  ["a search", ({ tree }) => tree.root.findByType(SearchField).props.onChange("Walk")],
]) {
  test(`${name} writes the text first`, async t => {
    t.mock.method(native, "focus", () => {});
    const app = await typing(t, "first-" + name.replaceAll(" ", "-"));
    app.type(LONG + " typed");
    assert.equal(app.saved(), LONG);
    act(() => act_(app));
    assert.equal(app.saved(), LONG + " typed");
    assert.equal(app.work.at(-1), undefined);
  });

  if (name !== "a search") {
    test(`${name} does not take the place of text that cannot be saved`, async t => {
      const app = await typing(t, "refused-" + name.replaceAll(" ", "-"));
      app.type(LONG + " typed");
      app.deny();
      act(() => act_(app));
      assert.equal(app.editor().value, LONG + " typed");
      assert.equal(app.db.get("SELECT note_id FROM selections").note_id, "a");
      assert.equal(app.db.get("SELECT count(*) AS n FROM notes").n, 2);
      assert.equal(app.tree.root.findAllByType(Button).length, 1);
      assert.equal(app.work.at(-1).summary, "1 unsaved draft");
      app.db.raw.exec("DROP TRIGGER deny");
      act(app.tree.root.findByType(Button).props.onPress);
      assert.equal(app.saved(), LONG + " typed");
      assert.equal(app.work.at(-1), undefined);
    });
  }
}

test("a key that comes before a failed write is drawn goes into the draft", async t => {
  const app = await typing(t, "between");
  app.type(LONG + " typed");
  app.deny();
  const held = app.editor();
  act(() => {
    t.mock.timers.tick(400);
    held.onChange(LONG + " typed more");
  });
  assert.equal(app.editor().value, LONG + " typed more");
  assert.equal(app.tree.root.findAllByType(Button).length, 1);
  app.db.raw.exec("DROP TRIGGER deny");
  act(app.tree.root.findByType(Button).props.onPress);
  assert.equal(app.saved(), LONG + " typed more");
});

test("a write that fails after a pause keeps the text on screen as a draft", async t => {
  const app = await typing(t, "failed-pause");
  app.type(LONG + " typed");
  app.deny();
  app.wait(400);
  assert.equal(app.editor().value, LONG + " typed");
  assert.equal(app.tree.root.findAllByType(Button).length, 1);
  assert.equal(app.work.at(-1).summary, "1 unsaved draft");
});

test("a refused write that the next key saves, before it is drawn, leaves nothing held", async t => {
  const app = await typing(t, "refused-then-saved");
  app.type("Walk\nA");
  app.deny();
  // One turn of the app: the pause ends, its write fails, and a key comes before that is drawn.
  act(() => {
    t.mock.timers.tick(400);
    app.db.raw.exec("DROP TRIGGER deny");
    app.editor().onChange("Walk\nAB");
  });
  assert.equal(app.saved(), "Walk\nAB");
  assert.equal(app.editor().value, "Walk\nAB");
  assert.equal(app.work.at(-1), undefined);
  act(() => app.list().onSelectionChange(["b"]));
  assert.equal(app.editor().value, "Other");
  app.type("Other, typed in b");
  assert.equal(app.editor().value, "Other, typed in b");
  assert.equal(app.work.at(-1).summary, "1 unsaved draft");
  app.wait(400);
  assert.equal(app.saved("b"), "Other, typed in b");
  assert.equal(app.saved(), "Walk\nAB");
});

test("a clock set back does not stop the two second limit while keys go on", async t => {
  const app = await typing(t, "clock-back");
  let back = 0;
  const now = Date.now.bind(Date);
  t.mock.method(Date, "now", () => now() - back);
  let text = "Walk\n";
  app.type(text);
  back = 3_600_000;
  for (let i = 0; i < 100; i++) {
    app.wait(300);
    app.type(text += "x");
  }
  // 30 s of keys with no pause long enough to write.
  assert.ok(app.writes() >= 10, String(app.writes()));
  assert.ok(text.length - app.saved().length <= 7, app.saved());
});

test("text refused as its editor closes does not stay over another editor's note", async t => {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"] });
  const db = await openFixture(join(dir, "refused-closed"));
  setDb(db);
  const seen = {};
  function Reader({ name }) {
    seen[name] = useNotes(LOCAL_LIBRARY, false, undefined, () => () => {});
    return null;
  }
  const readers = names => createElement("group", undefined,
    ...names.map(name => createElement(Reader, { key: name, name })));
  let tree;
  act(() => { tree = create(readers(["staying", "closing"])); });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  act(seen.staying.create);
  act(() => seen.closing.change("Unwritten"));
  assert.equal(seen.staying.note.document, "Unwritten");
  db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
  act(() => tree.update(readers(["staying"])));
  assert.equal(seen.staying.note.document, "");
});

for (const command of [CloseWindow, Quit]) {
  test(`${command.id} writes what waits and ends the app with no question`, async t => {
    const app = await typing(t, "quit-" + command.id);
    app.type(LONG + " typed");
    assert.equal(app.work.at(-1).summary, "1 unsaved draft");
    const { registry } = app.tree.root.findByType(CommandWindow).props;
    act(() => { registry.invoke(command); });
    assert.equal(app.saved(), LONG + " typed");
    assert.equal(app.quits(), 1);
    assert.deepEqual(app.questions, []);
    assert.equal(app.work.at(-1), undefined);
  });

  test(`${command.id} asks when what waits cannot be written`, async t => {
    const app = await typing(t, "ask-" + command.id);
    app.type(LONG + " typed");
    app.deny();
    const { registry } = app.tree.root.findByType(CommandWindow).props;
    act(() => { registry.invoke(command); });
    assert.equal(app.quits(), 0);
    assert.equal(app.questions.at(-1).count, 1);
    assert.equal(app.editor().value, LONG + " typed");
  });
}

for (const reason of ["closed", "quit", "ended"]) {
  test(`the app's end writes what waits (${reason})`, async t => {
    t.mock.timers.enable({ apis: ["setTimeout", "Date"] });
    const db = await openFixture(join(dir, "end-" + reason));
    const closing = new Set();
    const report = trackDrafts(() => true, () => assert.fail(), () => assert.fail());
    const [seen] = observe(t, db, [LOCAL_LIBRARY], report, closing, true);
    act(seen[0].create);
    act(() => seen.at(-1).change("Last words"));
    assert.equal(db.get("SELECT document FROM notes").document, "");
    act(() => closing.forEach(end => end(reason)));
    assert.equal(db.get("SELECT document FROM notes").document, "Last words");
  });
}

test("a window that loses the keyboard, or is taken down, writes what waits", async t => {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"] });
  const db = await openFixture(join(dir, "blur"));
  setDb(db);
  const heard = new Set();
  const listen = handler => {
    heard.add(handler);
    return () => heard.delete(handler);
  };
  let notes;
  function Reader() {
    notes = useNotes(LOCAL_LIBRARY, false, undefined, () => () => {}, listen);
    return null;
  }
  let tree;
  act(() => { tree = create(createElement(SurfaceContext, { value: {} }, createElement(Reader))); });
  t.after(() => db.raw.close());
  const saved = () => db.get("SELECT document FROM notes").document;
  act(notes.create);
  act(() => notes.change("One"));
  act(() => heard.forEach(hear => hear({ kind: "focus" })));
  assert.equal(saved(), "");
  act(() => heard.forEach(hear => hear({ kind: "blur" })));
  assert.equal(saved(), "One");
  act(() => notes.change("Two"));
  act(() => tree.unmount());
  assert.equal(saved(), "Two");
  assert.equal(heard.size, 0);
});

test("a second editor shows the text as it is typed, and both may type", async t => {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"] });
  const db = await openFixture(join(dir, "two"));
  const counts = [];
  const report = trackDrafts(work => { counts.push(work?.summary); return true; }, () => assert.fail(), () => assert.fail());
  const [left, right] = observe(t, db, [LOCAL_LIBRARY, LOCAL_LIBRARY], report, new Set(), true);
  act(left[0].create);
  const saved = () => db.get("SELECT document FROM notes").document;
  act(() => left.at(-1).change("Left"));
  assert.equal(right.at(-1).note.document, "Left");
  assert.equal(saved(), "");
  act(() => right.at(-1).change("Left, right"));
  assert.equal(left.at(-1).note.document, "Left, right");
  assert.equal(left.at(-1).failure, undefined);
  act(() => left.at(-1).change("Left, right, left"));
  act(() => t.mock.timers.tick(400));
  assert.equal(saved(), "Left, right, left");
  assert.equal(right.at(-1).note.document, "Left, right, left");
  assert.equal(right.at(-1).failure, undefined);
  assert.deepEqual(counts.filter(Boolean).filter(count => count !== "1 unsaved draft" && count !== "2 unsaved drafts"), []);
  assert.equal(counts.at(-1), undefined);
  // A second editor that makes a note writes the first one's text before it.
  act(() => left.at(-1).change("Before"));
  act(right.at(-1).create);
  assert.deepEqual(db.raw.all("SELECT document FROM notes ORDER BY id").map(row => row.document), ["Before", ""]);
});

// One editor holds a refused draft while the other has typed text that waits.
// Retry and Save a Copy write that text first.
for (const action of ["Retry", "Save a Copy"]) {
  test(`${action} writes the text another editor holds first, and loses neither`, async t => {
    t.mock.timers.enable({ apis: ["setTimeout", "Date"] });
    const db = await openFixture(join(dir, "held-" + action.replaceAll(" ", "-")));
    const counts = [];
    const report = trackDrafts(work => { counts.push(work?.summary); return true; }, () => assert.fail(), () => assert.fail());
    const [left, right] = observe(t, db, [LOCAL_LIBRARY, LOCAL_LIBRARY], report, new Set(), true);
    const texts = () => db.raw.all("SELECT document FROM notes ORDER BY id").map(row => row.document);
    act(left[0].create);
    act(() => left.at(-1).change("Draft"));
    if (action === "Retry") {
      db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
      act(() => left.at(-1).flush());
      db.raw.exec("DROP TRIGGER deny");
    } else {
      act(() => db.run("UPDATE notes SET document = 'Theirs', revision = revision + 1", [], ["notes"]));
      act(() => left.at(-1).flush());
    }
    assert.equal(left.at(-1).failure, action === "Retry" ? "save" : "conflict");
    act(() => right.at(-1).change("Right"));
    assert.equal(right.at(-1).failure, undefined);
    assert.equal(left.at(-1).note.document, "Draft");
    assert.deepEqual(texts(), [action === "Retry" ? "" : "Theirs"]);

    act(left.at(-1).retry);
    assert.equal(right.at(-1).failure, undefined);
    if (action === "Retry") {
      // The draft was typed over older text: it does not take the newer text's place.
      assert.deepEqual(texts(), ["Right"]);
      assert.equal(left.at(-1).failure, "conflict");
      assert.equal(left.at(-1).note.document, "Draft");
      act(left.at(-1).retry);
    }
    assert.deepEqual(texts(), ["Right", "Draft"]);
    assert.equal(left.at(-1).failure, undefined);
    assert.equal(left.at(-1).note.document, "Draft");
    assert.equal(right.at(-1).note.document, "Draft");
    assert.equal(counts.at(-1), undefined);
    // Nothing is left waiting to be written over either of them.
    act(() => t.mock.timers.tick(2000));
    assert.deepEqual(texts(), ["Right", "Draft"]);
    assert.equal(right.at(-1).failure, undefined);
  });
}

for (const by of ["a window", "another program"]) {
  test(`text that waits stays on screen when ${by} writes the same note`, async t => {
    t.mock.timers.enable({ apis: ["setTimeout", "Date"] });
    const home = join(dir, "meanwhile-" + by.replaceAll(" ", "-"));
    const db = await openFixture(home);
    const [seen] = observe(t, db, [LOCAL_LIBRARY], undefined, new Set(), true);
    const current = () => seen.at(-1);
    act(current().create);
    act(() => current().change("Mine"));
    const theirs = "UPDATE notes SET document = 'Theirs', revision = revision + 1";
    if (by === "a window") {
      act(() => db.run(theirs, [], ["notes"]));
    } else {
      const other = await LiveDb.open(join(home, "apps", APP, "data", "notes.sqlite"));
      other.raw.exec(theirs);
      other.raw.close();
      // Any later write of the app's draws what the other one committed.
      act(() => db.run("UPDATE selections SET note_id = note_id", [], ["selections"]));
    }
    assert.equal(current().note.document, "Mine");
    act(() => t.mock.timers.tick(400));
    assert.equal(current().failure, "conflict");
    assert.equal(current().note.document, "Mine");
    assert.equal(db.get("SELECT document FROM notes").document, "Theirs");
    act(current().retry);
    assert.deepEqual(current().notes.map(row => row.document), ["Mine", "Theirs"]);
  });
}

test("a process killed while typing loses no more than the last two seconds", async t => {
  try {
    process.env.KIT_ADDON ??= addonPath();
  } catch (error) {
    if (process.env.CI) {
      throw error;
    }
    t.diagnostic("No native module. Using a rollback journal for the crash test.");
  }
  const home = join(dir, "killed");
  const data = join(home, "apps", APP, "data");
  await mkdir(data, { recursive: true });
  // Keys 100 ms apart for 4.5 s, with no pause long enough to write, then kill -9.
  const child = spawnSync(process.execPath, ["--input-type=module", "-e", `
    import { createElement } from "react";
    import { act, create } from "react-test-renderer";
    import { openNotesDb, setDb, useNotes } from ${JSON.stringify(url)};
    globalThis.IS_REACT_ACT_ENVIRONMENT = true;
    const db = await openNotesDb();
    if (!process.env.KIT_ADDON) {
      db.raw.exec("PRAGMA journal_mode = DELETE");
    }
    setDb(db);
    let notes;
    function Reader() {
      notes = useNotes(1);
      return null;
    }
    act(() => { create(createElement(Reader)); });
    act(() => { notes.create(); });
    const typed = [];
    const began = Date.now();
    while (Date.now() - began < 4500) {
      typed.push(Date.now());
      act(() => notes.change("k".repeat(typed.length)));
      await new Promise(done => setTimeout(done, 100));
    }
    process.stdout.write(JSON.stringify({ typed, killed: Date.now() }), () => process.kill(process.pid, "SIGKILL"));
  `], {
    cwd: dir, env: { ...process.env, HOME: home, KIT_APP_ID: APP, XDG_DATA_HOME: data },
    encoding: "utf8", timeout: 20000,
  });
  assert.equal(child.signal, "SIGKILL", child.stderr);
  const { typed, killed } = JSON.parse(child.stdout);
  const db = await openFixture(home);
  t.after(() => db.raw.close());
  const kept = db.get("SELECT document FROM notes").document.length;
  // A busy machine may fire the timer a little late.
  const due = typed.filter(at => at < killed - 2000 - 300).length;
  assert.ok(due > 10, String(due));
  assert.ok(kept >= due, `kept ${kept} of ${typed.length}, ${due} were due`);
});
