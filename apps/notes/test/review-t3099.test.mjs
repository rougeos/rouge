import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFile, mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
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
      export { CommandWindow, CloseWindow, Quit } from "@rouge-kit/commands";
      export { LiveDb, setDb } from "@rouge-kit/live-query";
      export { LOCAL_LIBRARY, openNotesDb, prepareLibrary } from "./library.ts";
      export { trackDrafts, useNotes } from "./useNotes.ts";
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
  Notes, List, DocumentEditor, SearchField, Button, native, SurfaceContext, WindowActionsContext, CommandWindow, CloseWindow, Quit,
} = await import(url);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const APP = "com.rougeos.Notes";
async function openFixture(home) {
  const data = join(home, "apps", APP, "data");
  await mkdir(data, { recursive: true });
  return openNotesDb(data);
}

// Most checks are about what a write does: their editors write at once, as a
// pause would. The checks of the pause itself pass `isHeld`.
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

// Review probes (T3099). Each fails when typing is lost or shown wrongly. At f8e07c1fbd 1a, 1b, 1c,
// 2 and 3 failed. At 7e0d7461ac only 3 and 7 fail.

// A write from a pause is refused once (another program holds the file for a moment), and the next
// key is handled before that refusal is drawn. Both happen in one act(), as one turn of the app.
async function refusedThenSaved(t, name) {
  const app = await typing(t, name);
  app.type("Walk\nA");
  app.deny();
  act(() => {
    t.mock.timers.tick(400);
    app.db.raw.exec("DROP TRIGGER deny");
    app.editor().onChange("Walk\nAB");
  });
  assert.equal(app.saved(), "Walk\nAB", "the key after the refusal is written");
  return app;
}

test("probe 1a: after a refused write that the next key saves, the editor shows what is saved", async t => {
  const app = await refusedThenSaved(t, "probe-1a");
  assert.equal(app.editor().value, "Walk\nAB");
});

test("probe 1b: ... and another note can be opened", async t => {
  const app = await refusedThenSaved(t, "probe-1b");
  act(() => app.list().onSelectionChange(["b"]));
  assert.equal(app.editor().value, "Other");
});

test("probe 1c: ... and what is typed in the other note is written", async t => {
  const app = await refusedThenSaved(t, "probe-1c");
  act(() => app.list().onSelectionChange(["b"]));
  // The field of the opened note. A person types at its end.
  app.type(app.editor().value + " typed in b");
  app.wait(5000);
  const all = ["a", "b"].map(id => ({ note_id: id, document: app.saved(id) }));
  assert.ok(all.some(row => row.document.includes("typed in b")), JSON.stringify(all.map(r => [r.note_id, r.document.slice(0, 30)])) + " editor: " + app.editor().value.slice(0, 40));
});

test("probe 2: a clock set back does not stop the two second limit while keys go on", async t => {
  const app = await typing(t, "probe-2");
  let back = 0;
  const now = Date.now.bind(Date);
  t.mock.method(Date, "now", () => now() - back);
  app.type("Walk\n0");
  back = 3_600_000;
  let text = "Walk\n0";
  for (let i = 0; i < 100; i++) {
    app.wait(300);
    app.type(text += "x");
  }
  assert.ok(app.writes() >= 10, `30 s of typing with no pause: ${app.writes()} writes, the saved text is ${JSON.stringify(app.saved().slice(0, 20))}`);
});

test("probe 3: text whose write fails as the window is taken down is still asked about or kept", async t => {
  const app = await typing(t, "probe-3");
  app.type("Walk\nunwritten");
  app.deny();
  act(() => app.tree.unmount());
  assert.equal(app.saved(), LONG);
  assert.notEqual(app.work.at(-1), undefined, "the app says it has no unfinished work, and the text is nowhere");
});

test("probe 4: another program deletes the note while its text waits", async t => {
  const app = await typing(t, "probe-4");
  app.type("Walk\nkept");
  app.db.run("DELETE FROM selections", [], ["selections"]);
  app.db.run("DELETE FROM notes WHERE note_id = 'a'", [], ["notes"]);
  app.wait(2000);
  assert.equal(app.editor().value, "Walk\nkept");
  act(() => app.tree.root.findByType(Button).props.onPress());
  assert.equal(app.db.get("SELECT count(*) AS n FROM notes WHERE document = ?", ["Walk\nkept"]).n, 1);
});

test("probe 5: keys from one render's handler across a write, then more keys", async t => {
  const app = await typing(t, "probe-5");
  const early = app.editor().onChange;
  act(() => {
    early("Walk\n1");
    early("Walk\n12");
    t.mock.timers.tick(400);
    early("Walk\n123");
    t.mock.timers.tick(400);
    early("Walk\n1234");
  });
  app.wait(2000);
  assert.equal(app.saved(), "Walk\n1234");
  assert.equal(app.editor().value, "Walk\n1234");
});

test("probe 6: a refused write while another note is chosen keeps the text and the note", async t => {
  const app = await typing(t, "probe-6");
  app.type("Walk\nkept");
  app.deny();
  act(() => app.list().onSelectionChange(["b"]));
  assert.equal(app.editor().value, "Walk\nkept");
  assert.deepEqual(app.list().selected, ["a"]);
  app.db.raw.exec("DROP TRIGGER deny");
  app.type("Walk\nkept more");
  assert.equal(app.saved(), "Walk\nkept more");
});

// Two editors of one library; `closing` can be taken down.
async function pair(t, name) {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"] });
  const passed = Date.now.bind(Date);
  t.mock.method(performance, "now", () => passed());
  const db = await openFixture(join(dir, name));
  setDb(db);
  const seen = {};
  const work = [];
  const report = trackDrafts(value => { work.push(value?.summary); return true; }, () => {}, () => {});
  function Reader({ name }) {
    seen[name] = useNotes(LOCAL_LIBRARY, false, report, () => () => {});
    return null;
  }
  const readers = names => createElement("group", undefined,
    ...names.map(name => createElement(Reader, { key: name, name })));
  let tree;
  act(() => { tree = create(readers(["staying", "other"])); });
  t.after(() => {
    act(() => tree.unmount());
    db.raw.close();
  });
  act(() => { seen.staying.create(); });
  const deny = () => db.raw.exec("CREATE TEMP TRIGGER deny BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'blocked'); END");
  const allow = () => db.raw.exec("DROP TRIGGER deny");
  const texts = () => db.raw.all("SELECT document FROM notes ORDER BY id").map(row => row.document);
  return { db, seen, work, deny, allow, texts, close: name => act(() => tree.update(readers(["staying", "other"].filter(n => n !== name)))) };
}

test("probe 7: text shown by a second editor is not lost when the editor that typed it closes", async t => {
  const app = await pair(t, "probe-7");
  act(() => app.seen.other.change("Unwritten"));
  assert.equal(app.seen.staying.note.document, "Unwritten");
  app.deny();
  app.close("other");
  app.allow();
  assert.ok(app.seen.staying.note.document === "Unwritten" || app.texts().includes("Unwritten"),
    `shown ${JSON.stringify(app.seen.staying.note.document)}, saved ${JSON.stringify(app.texts())}, unsaved work: ${app.work.at(-1)}`);
});

test("probe 8: keys while a write is refused again and again, some before it is drawn, then accepted", async t => {
  const app = await typing(t, "probe-8");
  app.type("Walk\n1");
  app.deny();
  act(() => {
    t.mock.timers.tick(400);
    const change = app.editor().onChange;
    change("Walk\n12");
    change("Walk\n123");
  });
  assert.equal(app.editor().value, "Walk\n123");
  app.type("Walk\n1234");
  assert.equal(app.editor().value, "Walk\n1234");
  act(() => {
    const change = app.editor().onChange;
    change("Walk\n12345");
    app.db.raw.exec("DROP TRIGGER deny");
    change("Walk\n123456");
    change("Walk\n1234567");
    t.mock.timers.tick(400);
    change("Walk\n12345678");
  });
  app.wait(2000);
  assert.equal(app.saved(), "Walk\n12345678");
  assert.equal(app.editor().value, "Walk\n12345678");
  assert.equal(app.work.at(-1), undefined);
  // The same again, refused from the start and accepted before anything is drawn, twice over.
  for (const text of ["Walk\nA", "Walk\nB"]) {
    app.type(text);
    app.deny();
    act(() => {
      t.mock.timers.tick(400);
      const change = app.editor().onChange;
      change(text + "1");
      app.db.raw.exec("DROP TRIGGER deny");
      change(text + "12");
    });
    assert.equal(app.saved(), text + "12");
    assert.equal(app.editor().value, text + "12");
    assert.equal(app.work.at(-1), undefined);
  }
  act(() => app.list().onSelectionChange(["b"]));
  assert.equal(app.editor().value, "Other");
});

test("probe 9: a draft's success does not lose another editor's refused text that is not yet drawn", async t => {
  const app = await pair(t, "probe-9");
  act(() => app.seen.staying.change("Draft"));
  app.deny();
  act(() => app.seen.staying.flush());
  app.allow();
  act(() => app.seen.other.change("Theirs"));
  app.deny();
  act(() => {
    t.mock.timers.tick(400);
    app.allow();
    app.seen.staying.change("Draft more");
  });
  assert.equal(app.seen.other.failure !== undefined, true);
  assert.equal(app.seen.other.note.document, "Theirs");
  assert.equal(app.seen.staying.note.document, "Draft more");
});
