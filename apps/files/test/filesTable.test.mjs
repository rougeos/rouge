import assert from "node:assert/strict";
import fs from "node:fs";
import promises, { mkdir, mkdtemp, open, rename, rm, stat, utimes, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { byteNames } from "../src/byteNames.ts";
import { drawOwnSvg, installIconHost } from "./iconHost.mjs";

installIconHost();

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-table-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "table.mjs");
await build({
  stdin: {
    contents: `export { FilesTable } from "./src/filesTable.tsx";
      export { Files } from "./src/files.tsx";
      export { FilesToolbar } from "./src/filesToolbar.tsx";
      export { FolderCache } from "./src/folderCache.ts";
      export { useVisiblePictures } from "./src/useVisiblePictures.ts";
      export { FolderCacheContext } from "./src/useFolder.ts";
      export { FilesWindowContext } from "./src/useWindowState.ts";
      export { startFiles } from "./src/startFiles.tsx";
      export { FilesWindows } from "./src/windowState.ts";
      export { serveShowRequests } from "@rouge-kit/apps";
      export { LiveDb } from "@rouge-kit/live-query";
      export { FILES_KEYMAP, FILES_MENUS, Open } from "./src/commands.ts";
      export { CommandRegistry, CommandWindow } from "@rouge-kit/commands";
      export { Fakes, fake, realOf, useDisplayScale, native } from "@rouge-kit/react";
      export { drawnIcons, Table } from "@rouge-kit/components";`,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});
const {
  Files, FilesTable, FilesToolbar, FolderCacheContext, FilesWindowContext, FILES_KEYMAP, FILES_MENUS, Open,
  CommandRegistry, CommandWindow, drawnIcons, Table, startFiles, FilesWindows, LiveDb, native, serveShowRequests,
  FolderCache, Fakes, fake, realOf, useDisplayScale, useVisiblePictures,
} = await import(pathToFileURL(bundle).href);

test("Browse Home offers Open on directory rows and only for one selected folder", async t => {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  const registry = new CommandRegistry({ keymap: FILES_KEYMAP, platform: "other" });
  const shortcut = key => registry.key({ key, cmd: true, ctrl: true, alt: false, shift: false });
  const opened = [];
  const selected = [];
  const folder = { name: "Work", kind: "directory" };
  const file = { name: "notes", kind: "file" };
  const rows = [folder, file, { name: "Alias", kind: "symlink" }, { name: "pipe", kind: "other" }];
  let tree;
  await act(() => { tree = create(null); });
  t.after(async () => {
    await act(() => tree.unmount());
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  const show = async (selection, entries = rows) => {
    await act(() => tree.update(createElement(CommandWindow, { registry, isActive: false },
      createElement(FilesTable, {
        rows: entries, byName: new Map(entries.map(entry => [entry.name, entry])), selected: selection,
        path: "", title: "Files", emptyContent: undefined, testID: "files",
        sort: { column: "name", direction: "ascending" },
        hasFileOpening: false, canOpenSelection: false, onOpen: keys => opened.push(...keys), onSelect: names => selected.push(names), onSort: () => {},
      }))));
    return tree.root.findByType(Table).props;
  };
  const table = await show([]);
  assert.deepEqual(rows.map(table.isOpenable), [true, false, false, false]);
  assert.equal(registry.invoke(Open), false);
  assert.equal(shortcut("a"), true);
  assert.deepEqual(selected, [["Work", "notes", "Alias", "pipe"]]);
  table.onOpen(["Work"]);
  assert.deepEqual(opened, ["Work"]);
  await show(["Work"]);
  assert.equal(shortcut("o"), true);
  const grid = tree.root.findByProps({ role: "grid" });
  await act(() => grid.props.onFocusWithin(true));
  const [work, notes] = tree.root.findByType("tlist").props.items;
  assert.equal(work.c0, "Work");
  assert.ok(work.d0 && work.a0);
  assert.notEqual(work.d0, work.a0);
  assert.ok(!notes.a0);
  await act(() => grid.props.onKeyDown({ key: "ArrowDown" }));
  assert.deepEqual(selected.at(-1), ["notes"]);
  assert.deepEqual(opened, ["Work", "Work"]);
  for (const selection of [["notes"], ["Work", "notes"], ["gone"]]) {
    const current = await show(selection);
    assert.equal(shortcut("ArrowDown"), false);
    current.onOpen(selection);
  }
  const changed = await show(["Work"], [{ name: "Work", kind: "file" }, file]);
  assert.equal(changed.isOpenable(changed.rows[0]), false);
  assert.equal(registry.invoke(Open), false);
  changed.onOpen(["Work"]);
  await show([], []);
  assert.equal(shortcut("a"), false);
  assert.equal(shortcut("o"), false);
  assert.deepEqual(opened, ["Work", "Work"]);
});

test("the Name column requests a middle cut and keeps the full text and selection keys", async t => {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  const prefix = "North coast survey and map of the surrounding islands for publication - rev ";
  const names = ["01.pdf", "02.pdf", "02.docx"].map(end => prefix + end);
  const bytes = Buffer.concat([Buffer.from(prefix), Buffer.of(255), Buffer.from(".pdf")]);
  const [escaped] = byteNames([{ name: bytes }]);
  const rows = [...names.map(name => ({ name, kind: "file" })), { ...escaped, kind: "file" }];
  const registry = new CommandRegistry({ keymap: FILES_KEYMAP, platform: "other" });
  const selected = [];
  let tree;
  t.after(async () => {
    await act(() => tree?.unmount());
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  await act(() => {
    tree = create(createElement(CommandWindow, { registry, isActive: false },
      createElement(FilesTable, {
        rows, byName: new Map(rows.map(row => [row.name, row])), selected: [names[2]],
        path: "", title: "Maps", emptyContent: undefined, testID: "files",
        sort: { column: "name", direction: "ascending" },
        hasFileOpening: false, canOpenSelection: false, onOpen: () => {}, onSelect: keys => selected.push(keys), onSort: () => {},
      })));
  });
  const { columns } = tree.root.findByType(Table).props;
  assert.deepEqual(columns.filter(column => column.cut === "middle").map(column => column.id), ["name"]);
  const { items } = tree.root.findByType("tlist").props;
  assert.deepEqual(items.map(item => item.c0), [...names, prefix + "\\xFF.pdf"]);
  assert.deepEqual(items.filter(item => item.isSelected).map(item => item.key), [names[2]]);
  assert.deepEqual(items.map(item => item.c3), ["PDF", "PDF", "File", "PDF"]);
  const grid = tree.root.findByProps({ role: "grid" });
  await act(() => grid.props.onKeyDown({ key: "ArrowDown" }));
  assert.deepEqual(selected, [[escaped.name]]);
});

test("the Name icon follows the stored suffix when two labels need disambiguation", async t => {
  const cases = [
    ["PDF", "pdf"], ["TXT", "text"], ["md", "text"],
    ["ZIP", "archive"], ["gz", "archive"], ["tar", "archive"],
    ["pDf", "pdf"], ["ZiP", "archive"], ["unknown", "file"],
    ["GIF", "image"], ["WebP", "image"], ["jPeG", "image"], ["png", "image"],
    ["folder.pdf", "folder", "directory"], ["link.zip", "file", "symlink"],
  ];
  const rows = cases.flatMap(([extension, , kind = "file"]) => byteNames([
    { name: Buffer.concat([Buffer.of(255), Buffer.from("." + extension)]) },
    { name: Buffer.from("\\xFF." + extension) },
  ]).map(entry => ({ ...entry, kind })));
  const registry = new CommandRegistry({ keymap: FILES_KEYMAP, platform: "other" });
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  let tree;
  t.after(async () => {
    await act(() => tree?.unmount());
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  await act(() => {
    tree = create(createElement(CommandWindow, { registry, isActive: false },
      createElement(FilesTable, {
        rows, byName: new Map(rows.map(row => [row.name, row])), selected: [rows[0].name],
        path: "", title: "Files", emptyContent: undefined, testID: "files",
        sort: { column: "name", direction: "ascending" },
        hasFileOpening: false, canOpenSelection: false, onOpen: () => {}, onSelect: () => {}, onSort: () => {},
      })));
  });
  const { items } = tree.root.findByType("tlist").props;
  assert.notEqual(items[0].c0, items[1].c0);
  assert.deepEqual(items.map(item => [item.key, item.c0]), rows.map(row => [row.name, row.label]));
  assert.deepEqual(items.filter(item => item.isSelected).map(item => item.key), [rows[0].name]);
  const { icon } = tree.root.findByType(Table).props.columns[0];
  const expected = cases.flatMap(([, kind]) => [drawnIcons[kind], drawnIcons[kind]]);
  rows.forEach((row, index) => {
    assert.equal(icon(row), expected[index], row.label);
    assert.ok(items[index].d0);
  });
});

test("Control-W closes once on desktops where Control is the shortcut modifier", () => {
  const registry = new CommandRegistry({ keymap: FILES_KEYMAP, menus: FILES_MENUS, platform: "other" });
  const actions = [];
  registry.setWindowActions({ close: () => actions.push("close"), quit: () => actions.push("quit") });
  // On these desktops Control alone sets both flags.
  assert.equal(registry.key({ key: "w", ctrl: true, cmd: true, alt: false, shift: false }), true);
  assert.deepEqual(actions, ["close"]);
});

test("a reopened browser answers Open, opens an unselected folder and restores selection with Back", async t => {
  const home = await mkdtemp(join(dir, "home-"));
  await mkdir(join(home, "Study"));
  await writeFile(join(home, "Readme.txt"), "");
  await writeFile(join(home, "Study/Marker.txt"), "");
  await writeFile(join(home, "Card.png"), "");
  if (process.platform === "linux") {
    const raw = Buffer.concat([Buffer.from(home + "/"), Buffer.of(254)]);
    await mkdir(raw);
    await writeFile(Buffer.concat([raw, Buffer.of(47, 255)]), "bytes");
    await writeFile(Buffer.concat([raw, Buffer.from("/\\xFF")]), "literal");
  }
  // Keep the parent watch quiet for the whole visit. Otherwise delayed
  // setup events can invalidate a selection or the mount read we hold below.
  // New.txt and the replacement still go through real directory reads.
  t.mock.method(fs, "watch", () => ({ close() {}, on() {} }));
  syncBuiltinESMExports();
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
  const attempt = t.mock.method(FolderCache.prototype, "readThumbnail", async () => undefined);
  // Keep the browser, Table's row template and Kit's event dispatch together.
  const ops = [];
  const replies = [];
  const actions = [];
  const frames = [], answers = new Map(), raised = [];
  const folderIdentity = Buffer.of(1), itemIdentity = Buffer.of(2);
  let request, emit, allow = true, stopped = false;
  let send;
  const previous = globalThis.__kitHost;
  globalThis.__kitHost = {
    drawOwnSvg,
    isCommandLogo() { return true; },
    connect(listener) { send = event => listener(JSON.stringify(event)); },
    apply(batch) {
      const frame = JSON.parse(batch);
      ops.push(...frame.ops);
      if (frame.ops.some(op => op[0] === "pi")) frames.push(frame);
    },
    serveShowRequests(listener) {
      emit = (id, event = "request") => listener(JSON.stringify({ id, event }));
      return 5;
    },
    stopShowRequests() { stopped = true; },
    takeShowRequest() { return request; },
    comeForwardToShow(id, window) {
      if (allow) raised.push({ id, window });
      return allow;
    },
    answerShowRequest(id, kind, reason) {
      assert.ok(!answers.has(id));
      answers.set(id, reason || kind);
    },
    request(json) {
      const message = JSON.parse(json);
      if (message.op === "launched") replies.push(message);
      if (message.op === "closeWindow" || message.op === "quit") actions.push(message);
      return "null";
    },
    dropBytes() {},
  };
  t.after(() => {
    send?.({ t: "closing", reason: "quit" });
    globalThis.__kitHost = previous;
  });
  const db = await LiveDb.open(":memory:");
  const windows = new FilesWindows(db);
  const last = windows.create("Study");
  windows.retire(last);
  let observation;
  const identified = identity => ({ kind: "identified", identity });
  const identify = t.mock.fn(async (parent, names) => observation ?? ({
    directory: identified(folderIdentity), entries: names.map(() => identified(itemIdentity)),
  }));
  const key = windows.create();
  const other = windows.create("Study");
  await startFiles(home, db, undefined, identify, serveShowRequests);
  send({ t: "launch", kind: "restore", windows: ["unknown", last, last], ask: 1 });
  const row = name => ops.findLast(op => op[0] === "rd" && op[4].some(item => item.key === name));
  // Read the action numbers from the rendered row. A context menu can precede its press.
  const rowAction = (key, open = false) => {
    const id = row(key)[1];
    const op = ops.findLast(op => op[1] === id && (op[0] === "c" || (op[0] === "u" && op[2].template)));
    const template = (op[0] === "c" ? op[3] : op[2]).template;
    const handlers = node => node.props.role === "row" ? node.on : node.children?.map(handlers).find(Boolean);
    const on = handlers(template);
    const action = open ? on.actions[0] : on.press;
    assert.ok(Number.isInteger(action));
    send({ t: "row", id, key, action });
  };
  const until = async ready => {
    for (let i = 0; !ready() && i < 200; i++) await delay(10);
    assert.ok(ready());
  };
  await until(() => row("Readme.txt"));
  // Kit resolves the Open answer to a root by its first frame's ID.
  const browser = ops.find(op => op[0] === "c" && op[2] === "window");
  const title = root => {
    const op = ops.findLast(([kind, id, props]) => id === root && (kind === "c" || (kind === "u" && props.window)));
    return (op[0] === "c" ? op[3] : op[2]).window.title;
  };
  assert.equal(browser[3].window.id, last);
  assert.equal(title(browser[1]), "Files");
  assert.notEqual(key, last);
  await until(() => replies.length);
  assert.deepEqual(replies, [{ op: "launched", ask: 1, root: browser[1] }]);
  send({ t: "launch", kind: "open", paths: [home], ask: 2 });
  await until(() => replies.length === 2);
  assert.deepEqual(replies[1], { op: "launched", ask: 2, root: browser[1] });
  assert.deepEqual(windows.keys(), [key, other]);
  const id = row("Readme.txt")[1];
  assert.equal(attempt.mock.callCount(), 0);
  send({ t: "range", id, first: 0, last: 3 });
  // Each distinct entry gets exactly one attempt.
  await until(() => {
    const last = attempt.mock.calls.at(-1);
    return last && last.this.get("")?.entries.includes(last.arguments[1]);
  });
  const requested = new Set();
  for (const { arguments: [path, entry] } of attempt.mock.calls) {
    assert.equal(path, "");
    assert.equal(entry.name, "Card.png");
    assert.ok(!requested.has(entry));
    requested.add(entry);
  }
  const cache = attempt.mock.calls.at(-1).this;
  const active = () => db.get("SELECT window_key FROM last_active_window").window_key;
  assert.equal(active(), null);
  send({ t: "windowfocus", root: browser[1], on: true, ms: 1 });
  assert.equal(active(), key);
  send({ t: "windowfocus", root: browser[1], on: false, ms: 2 });
  assert.equal(active(), key);
  rowAction("Readme.txt");
  await until(() => row("Readme.txt")[4].some(item => item.key === "Readme.txt" && item.isSelected));
  // Table's named Open selects before opening.
  rowAction("Study", true);
  assert.equal(windows.get(key).path, "Study");
  await until(() => row("Marker.txt"));
  assert.equal(title(browser[1]), "Study");
  const back = ops.find(op => op[0] === "c" && op[3].id === "files-toolbar-back");
  send({ t: "press", id: back[1] });
  assert.equal(windows.get(key).path, "");
  assert.deepEqual(windows.get(key).selected, ["Study"]);

  await t.test("the Files sidebar saves a released width and keeps it across a narrow window and collapse", async t => {
    await until(() => row("Study")[4].some(item => item.key === "Study" && item.isSelected));
    const visit = windows.get(key);
    const idOf = name => ops.findLast(op => op[0] === "c" && op[3].id === name)[1];
    const split = idOf("files-split"), divider = idOf("files-split-divider-sidebar");
    const pane = idOf("files-split-sidebar"), button = idOf("files-toolbar-sidebar");
    const table = idOf("files-table");
    const mark = ops.find(op => op[0] === "u" && op[1] === divider && op[2].handle_of)[2].handle_of;
    const range = () => ops.findLast(op => op[0] === "u" && op[1] === divider && op[2].range)?.[2].range;
    send({ t: "size", id: split, w: 980, h: 600 });
    await until(() => range()?.max === 320);
    assert.deepEqual(range(), { v: 200, min: 160, max: 320 });

    // Selection proofs can commit in parallel. Count only the sidebar's actual writes.
    db.raw.exec(`CREATE TEMP TABLE saved_sidebar (id TEXT, width INTEGER, hidden INTEGER);
      CREATE TEMP TRIGGER track_sidebar AFTER UPDATE OF sidebar_width, sidebar_hidden ON open_windows
      BEGIN INSERT INTO saved_sidebar VALUES (new.window_key, new.sidebar_width, new.sidebar_hidden); END`);
    t.after(() => db.raw.exec("DROP TRIGGER track_sidebar; DROP TABLE saved_sidebar"));
    const saved = () => db.raw.all("SELECT width, hidden FROM saved_sidebar WHERE id = ? ORDER BY rowid", [key])
      .map(({ width, hidden }) => [width, hidden]);
    let room = 980;

    // Kit reports placement in points, including an up marked canceled for Escape.
    const drag = async (phase, placed, width = placed, canceled = false) => {
      const start = ops.length;
      send({ t: "drag", id: mark, phase, placed: [placed, 0], room: [room, 0], canceled });
      await until(() => ops.slice(start).some(op => op[0] === "u" && op[1] === pane && op[2].style?.w === width));
    };
    await drag("down", 200);
    await drag("move", 280);
    assert.deepEqual(saved(), []);
    await drag("up", 280);
    assert.deepEqual(saved(), [[280, 0]]);

    // Only 200 fits at minimum size. Neither an arrow at
    // the limit nor a canceled 20 pt drag should save a smaller preference.
    room = 680;
    send({ t: "focus", id: divider, on: true });
    send({ t: "size", id: split, w: room, h: 360 });
    await until(() => range()?.max === 200);
    assert.deepEqual(range(), { v: 200, min: 160, max: 200 });
    send({ t: "adjust", id: divider, step: 1 });
    await drag("down", 200);
    await drag("move", 180);
    await drag("up", 200, 280, true);
    assert.deepEqual(saved(), [[280, 0]]);
    const start = ops.length;
    send({ t: "keydown", id: divider, key: "Enter" });
    const panel = idOf("files-split-content-panel");
    const content = ops.findLast(op => op[0] === "a" && op[2] === panel)[1];
    const focus = () => ops.slice(start).find(op => op[0] === "ff" && op[1] === content);
    await until(focus);
    send({ t: "focusedfirst", ask: focus()[2], found: true });
    assert.deepEqual(saved(), [[280, 0], [280, 1]]);
    const reopening = ops.length;
    send({ t: "press", id: button });
    await until(() => idOf("files-split-divider-sidebar") !== divider);
    assert.ok(ops.slice(reopening).some(op => op[0] === "u" && op[1] === button && op[2].checked));
    assert.ok(!ops.slice(reopening).some(op => op[0] === "f" || op[0] === "ff"));
    assert.deepEqual(saved().at(-1), [280, 0]);
    room = 980;
    send({ t: "size", id: split, w: room, h: 600 });
    const restored = idOf("files-split-divider-sidebar");
    await until(() => ops.some(op => op[0] === "u" && op[1] === restored && op[2].range?.v === 280));
    send({ t: "adjust", id: restored, step: -1 });
    await until(() => saved().length === 4);
    assert.deepEqual(saved().at(-1), [279, 0]);
    assert.deepEqual(windows.get(key), visit);
    assert.equal(idOf("files-table"), table);
  });

  await t.test("Show waits for its own revealed row and restores the filtered visit on Back", async t => {
    // The real Kit handler, browser and table. Only identity, transport
    // and the compositor's acknowledgement come from this host.
    const ask = (id, name = "Readme.txt", folder = "") => {
      request = { folder: Buffer.from(folder), name: Buffer.from(name), folderIdentity, itemIdentity };
      emit(id);
    };
    const answer = async (id, kind) => {
      await until(() => answers.has(id));
      assert.equal(answers.get(id), kind);
    };
    const frameFor = async (id, name, folder = "", key = name) => {
      const next = frames.length;
      ask(id, name, folder);
      await until(() => frames[next] || answers.has(id));
      assert.equal(answers.get(id), undefined);
      const frame = frames[next];
      const [, root, askId] = frame.ops.find(op => op[0] === "pi");
      assert.equal(root, ops.findLast(op => op[0] === "c" && op[2] === "window")[1]);
      assert.ok(frame.ops.some(op => op[0] === "sh" && op[2].row === key));
      assert.ok(row(key)[4].some(item => item.key === key && item.isSelected));
      return (shown = true) => send({ t: "presentedin", ask: askId, shown });
    };
    const latest = () => row("Study")[4];
    await until(() => latest().some(row => row.key === "Study" && row.isSelected));
    const header = ops.find(op => op[0] === "c" && op[3].id === "files-table-h-name");
    send({ t: "press", id: header[1] });
    await until(() => windows.get(key).direction === "descending");
    const input = ops.find(op => op[0] === "c" && op[3].id?.startsWith("files-toolbar-search") && op[2] === "input");
    send({ t: "input", id: input[1], v: "Study", seq: 1 });
    await until(() => latest().length === 1 && latest()[0].key === "Study" && !latest()[0].isSelected);
    rowAction("Study");
    await until(() => windows.get(key).selected.length);
    const original = windows.get(key);
    ask(2, "Gone");
    await answer(2, "changed");
    observation = { directory: identified(Buffer.of(7)), entries: [identified(itemIdentity)] };
    ask(3);
    await answer(3, "changed");
    observation = { directory: identified(folderIdentity), entries: [identified(Buffer.of(8))] };
    ask(4);
    await answer(4, "changed");
    observation = { directory: identified(folderIdentity), entries: [{ kind: "unavailable" }] };
    ask(5);
    await answer(5, "noProof");
    observation = undefined;
    allow = false;
    ask(6);
    await answer(6, "noAnswer");
    allow = true;
    assert.deepEqual(windows.get(key), original);
    assert.equal(latest().length, 1);
    assert.deepEqual(raised, []);

    const before = identify.mock.callCount();
    const present = await frameFor(7, "Readme.txt");
    assert.equal(identify.mock.callCount(), before + 1);
    assert.deepEqual(raised, [{ id: 7, window: last }]);
    const proof = db.get("SELECT selection_proof FROM open_windows WHERE window_key = ?", [key]);
    assert.deepEqual(JSON.parse(proof.selection_proof).items, [itemIdentity.toString("base64")]);
    ask(8);
    await answer(8, "noAnswer");
    // A frame for the batch could belong to another window.
    send({ t: "presented", seq: frames.at(-1).seq, ms: 1 });
    await delay(0);
    assert.equal(answers.has(7), false);
    present();
    await answer(7, "shown");
    send({ t: "press", id: back[1] });
    await until(() => latest().length === 1 && latest()[0].key === "Study" && latest()[0].isSelected);
    assert.deepEqual(windows.get(key), original);

    (await frameFor(9, "Readme.txt"))();
    await answer(9, "shown");
    const again = await frameFor(10, "Readme.txt");
    emit(10, "ended");
    await answer(10, "noAnswer");
    const old = await frameFor(11, "Marker.txt", "Study");
    again();
    await delay(0);
    assert.equal(answers.has(11), false);
    send({ t: "press", id: back[1] });
    await answer(11, "noAnswer");
    old();
    (await frameFor(17, "Readme.txt"))(false);
    await answer(17, "noAnswer");
    const stale = await frameFor(15, "Readme.txt");
    const listed = cache.get("");
    await writeFile(join(home, "New.txt"), "");
    await cache.prepareForOpen("");
    await until(() => cache.get("") && cache.get("") !== listed);
    stale();
    await answer(15, "noAnswer");

    if (process.platform === "linux") {
      (await frameFor(16, Buffer.of(255), Buffer.of(254), "\0ff"))();
      await answer(16, "shown");
      assert.equal(windows.get(key).path, "\0fe");
      assert.equal(title(browser[1]), "\\xFE");
      assert.deepEqual(windows.get(key).selected, ["\0ff"]);
      assert.deepEqual(identify.mock.calls.at(-1).arguments[1], [Buffer.of(255)]);
    }

    const others = windows.keys().filter(id => id !== key);
    const late = await frameFor(12, "Readme.txt");
    send({ t: "windowclosed", root: browser[1] });
    await answer(12, "noAnswer");
    assert.deepEqual(windows.keys(), others);
    ask(13, "Gone");
    await answer(13, "changed");
    assert.deepEqual(windows.keys(), others);
    const fresh = await frameFor(14, "Marker.txt", "Study");
    assert.notEqual(frames.at(-1).ops.find(op => op[0] === "pi")[1], browser[1]);
    late();
    await delay(0);
    assert.equal(answers.has(14), false);
    fresh();
    await answer(14, "shown");
    assert.equal(windows.keys().length, others.length + 1);
    assert.ok(!windows.keys().includes(key));

    await t.test("Show confirms an unwatched folder only after its mount read and frame agree", async t => {
      t.mock.method(fs, "watch", () => { throw new Error("no watch"); });
      syncBuiltinESMExports();
      t.after(() => {
        t.mock.restoreAll();
        syncBuiltinESMExports();
      });
      const refresh = cache.refresh.bind(cache);
      for (const [id, outcome] of [[18, "early"], [19, "late"], [20, "replaced"], [21, "ended"], [22, "hidden"]]) {
        const folder = `Work-${id}`;
        const name = "report.txt";
        await mkdir(join(home, folder));
        await writeFile(join(home, folder, name), "a");
        const before = identify.mock.callCount();
        const gate = Promise.withResolvers();
        let held = false;
        // Let the initial proof finish. Hold only the read that starts
        // when the raised window subscribes, before it checks the stamp.
        const read = t.mock.method(cache, "refresh", async (path, entry) => {
          if (path === folder && raised.at(-1)?.id === id) {
            held = true;
            await gate.promise;
          }
          await refresh(path, entry);
        });
        try {
          const present = await frameFor(id, name, folder);
          await until(() => held);
          if (outcome === "late") {
            gate.resolve();
            await until(() => cache.get(folder));
          }
          present(outcome !== "hidden");
          if (outcome !== "hidden" && outcome !== "late") {
            await new Promise(resolve => setImmediate(resolve));
            assert.equal(answers.has(id), false);
          }
          if (outcome === "ended") emit(id, "ended");
          if (outcome === "ended" || outcome === "hidden") {
            await answer(id, "noAnswer");
          } else {
            if (outcome === "replaced") {
              await writeFile(join(home, "replacement"), "b");
              await rename(join(home, "replacement"), join(home, folder, name));
            }
            gate.resolve();
            await answer(id, outcome === "replaced" ? "noAnswer" : "shown");
          }
          assert.equal(identify.mock.callCount(), before + 1);
        } finally {
          gate.resolve();
          read.mock.restore();
        }
      }
    });
  });

  await t.test("Command-W closes only the focused browser and Files answers another Open", async () => {
    const root = ops.findLast(op => op[0] === "c" && op[2] === "window")[1];
    send({ t: "windowfocus", root, on: true, ms: 3 });
    const focused = active();
    assert.ok(focused);
    const kept = windows.keys().filter(id => id !== focused);
    const command = { t: "key", root, cmd: true, ctrl: false };
    send({ ...command, key: "w", root: browser[1] }); // The retired surface.
    send({ ...command, key: "q" });
    send({ t: "key", root, key: "w" });
    send({ t: "key", root, key: "w", cmd: false, ctrl: true });
    send({ ...command, key: "w", ctrl: true });
    assert.deepEqual(actions, []);
    send({ ...command, key: "w" });
    assert.deepEqual(actions, [{ op: "closeWindow", root }]);
    assert.ok(windows.keys().includes(focused));
    send({ t: "windowclosed", root });
    assert.deepEqual(windows.keys(), kept);
    assert.equal(stopped, false);
    send({ t: "launch", kind: "open", paths: [home], ask: 3 });
    await until(() => replies.length === 3);
    assert.ok(replies[2].root && replies[2].root !== root);
  });

  await t.test("Columns names the window after the selected folder and List after its parent", async () => {
    const root = replies[2].root;
    const view = name => {
      const button = ops.findLast(op => op[0] === "c" && op[3].id === "files-toolbar-view-" + name);
      send({ t: "press", id: button[1] });
    };
    assert.equal(title(root), "Files");
    rowAction("Study");
    await until(() => row("Study")[4].some(item => item.key === "Study" && item.isSelected));
    view("columns");
    await until(() => title(root) === "Study");
    view("list");
    await until(() => title(root) === "Files");
  });

  await t.test("a late restore and Command-N give each browser its own selection and close target", async () => {
    const homeRoot = replies[2].root;
    const created = () => ops.filter(op => op[0] === "c" && op[2] === "window");
    const first = created().at(-1)[3].window.id;
    const count = created().length;
    send({ t: "launch", kind: "restore", windows: [first, other, "unknown", other], ask: 4 });
    await until(() => replies.length === 4);
    assert.equal(created().length, count + 1);
    const study = created().at(-1);
    assert.equal(study[3].window.id, other);
    assert.deepEqual(replies[3], { op: "launched", ask: 4, root: study[1] });
    send({ t: "windowfocus", root: study[1], on: true, ms: 4 });
    assert.equal(active(), other);
    rowAction("Marker.txt");
    await until(() => windows.get(other).selected.includes("Marker.txt"));
    send({ t: "key", root: study[1], key: "n", cmd: true, ctrl: false });
    await until(() => created().length === count + 2);
    const fresh = created().at(-1);
    const id = fresh[3].window.id;
    assert.notEqual(id, first);
    assert.notEqual(id, other);
    assert.equal(windows.get(id).path, "Study");
    assert.deepEqual(windows.get(id).selected, []);
    send({ t: "windowfocus", root: fresh[1], on: true, ms: 5 });
    send({ t: "key", root: fresh[1], key: "w", cmd: true, ctrl: false });
    assert.deepEqual(actions.at(-1), { op: "closeWindow", root: fresh[1] });
    send({ t: "windowclosed", root: fresh[1] });
    assert.equal(windows.get(id), undefined);
    assert.deepEqual(windows.get(other).selected, ["Marker.txt"]);
    send({ t: "windowfocus", root: homeRoot, on: true, ms: 6 });
    assert.equal(windows.get(active()).path, "");
    assert.equal(title(homeRoot), "Files");
    assert.equal(title(study[1]), "Study");
  });
  send({ t: "closing", reason: "quit" });
  assert.ok(stopped);
});

test("Open refuses a displayed directory while its parent listing is stale or replaced", async t => {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  const db = await LiveDb.open(":memory:");
  t.mock.method(native, "publishCommands", () => {});
  const browser = new FilesWindows(db).open();
  browser.update({ path: "Project", selected: ["Pictures"] });
  const original = { entries: [{ name: "Pictures", kind: "directory" }] };
  const home = { entries: [] };
  let current = original, notify, tree;
  const cache = {
    get(path, displayed) {
      if (path !== "Project") return home;
      return current ?? (displayed ? original : undefined);
    },
    subscribe(path, listener) {
      if (path === "Project") notify = listener;
      return () => {};
    },
  };
  t.after(async () => {
    await act(() => tree?.unmount());
    browser.finish("ended");
    db.raw.close();
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  await act(() => {
    tree = create(createElement(FolderCacheContext.Provider, { value: cache },
      createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files" }))));
  });
  const table = () => tree.root.findByType(Table).props;
  const toolbar = () => tree.root.findByType(FilesToolbar).props;
  const { registry } = tree.root.findByType(CommandWindow).props;
  // Files is embedded here. It must not ask the host window to close.
  const mod = key => registry.key({ key, cmd: true, ctrl: registry.platform === "other", alt: false, shift: false });
  assert.equal(mod("w"), false);
  const pane = tree.root.findByProps({ name: "table", isFocusScope: true });
  const focus = pane.find(node => typeof node.type === "string" && node.props.onFocusWithin);
  await act(() => focus.props.onFocusWithin(true));
  const shown = browser.get();
  // A pending read hides the old snapshot from commands. A replacement
  // can also be ready in the cache before React commits the next rows.
  const old = table();
  for (const next of [
    undefined,
    { entries: [], error: "ENOENT" },
    { entries: [{ name: "Pictures", kind: "file" }] },
    { entries: original.entries },
  ]) {
    current = next;
    await act(() => { assert.equal(registry.invoke(Open), true); });
    assert.equal(browser.get(), shown);
    await act(() => table().onOpen(["Pictures"]));
    assert.equal(browser.get(), shown);
    assert.equal(toolbar().canGoBack, false);
  }
  await act(() => notify());
  await act(() => old.onOpen(["Pictures"]));
  assert.equal(browser.get(), shown);
  await act(() => { assert.equal(registry.invoke(Open), true); });
  assert.equal(browser.get().path, "Project/Pictures");
  assert.equal(toolbar().canGoBack, true);
  await act(() => toolbar().onStep(-1));
  assert.deepEqual(browser.get().selected, ["Pictures"]);
  await act(() => { assert.equal(mod("]"), true); });
  assert.equal(browser.get().path, "Project/Pictures");
  await act(() => { assert.equal(mod("["), true); });
  assert.deepEqual(browser.get().selected, ["Pictures"]);

  // A file replacing the selected directory loses the highlight. Changing
  // back to a directory must not enable Open without a new selection.
  current = { entries: [{ name: "Pictures", kind: "file" }] };
  await act(() => notify());
  assert.deepEqual(table().selected, []);
  current = original;
  await act(() => notify());
  await act(() => { assert.equal(registry.invoke(Open), false); });
  assert.equal(browser.get().path, "Project");
  assert.deepEqual(browser.get().selected, []);
  await act(() => browser.update({ selected: ["Pictures"] }));
  await act(() => { assert.equal(registry.invoke(Open), true); });
  assert.equal(browser.get().path, "Project/Pictures");
  assert.equal(toolbar().canGoBack, true);
});

test("the List loads only visible pictures and retires a size, replacement and visit with the same name", async t => {
  const home = await mkdtemp(join(dir, "photos-"));
  const name = "A.jpg";
  const sub = join(home, "Study");
  await mkdir(sub);
  for (const key of [name, "B.png", "C.avif", "Note.pdf", "Web.gif"]) await writeFile(join(home, key), key);
  await writeFile(join(sub, name), "study");
  const study = (await stat(sub)).ino;

  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  t.mock.method(native, "publishCommands", () => {});
  let changed;
  t.mock.method(fs, "watch", (_, options, receive) => {
    changed ??= receive;
    return { close() {}, on() {} };
  });
  syncBuiltinESMExports();
  const files = [];
  const cache = new FolderCache(home, undefined, async (parent, key) => {
    const base = (await parent.stat()).ino === study ? sub : home;
    const file = await open(join(base, key), "r");
    files.push(file);
    return { kind: "opened", file, facts: await file.stat({ bigint: true }) };
  });
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  let scale = 1, tree;
  const calls = [];
  // Only the decoder is controlled after the source has been opened.
  const read = request => {
    const work = Promise.withResolvers();
    calls.push({ ...request, finish: work.resolve });
    return work.promise;
  };
  const fakes = [
    fake(useDisplayScale, () => scale),
    fake(useVisiblePictures, (source, options, ...rest) =>
      realOf(useVisiblePictures)(source, { ...options, read }, ...rest)),
  ];
  const show = () => createElement(Fakes, { fakes },
    createElement(FolderCacheContext.Provider, { value: cache },
      createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files" }))));
  const list = () => tree.root.find(node => node.type === "tlist" && node.props.testID === "files-table-list").props;
  const row = key => list().items.find(item => item.key === key);
  const until = async ready => {
    for (let n = 0; !ready() && n < 200; n++) await act(async () => { await delay(10); });
    assert.ok(ready());
  };
  t.after(async () => {
    await act(() => tree?.unmount());
    for (const call of calls) call.finish({ kind: "canceled" });
    browser.finish("closed");
    cache.close();
    db.raw.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
    await until(() => files.every(file => file.fd === -1));
  });
  await cache.preload("");
  await act(() => { tree = create(show()); });
  assert.equal(list().estimate, 24);
  const icon = row(name).d0;
  assert.ok(icon);
  assert.equal(row(name).p0, null);
  assert.equal(files.length, 0);

  // The directory and first image are visible. No offscreen row opens.
  await act(() => list().onRange(0, 2));
  await until(() => calls.length === 1);
  assert.equal(await calls[0].file.readFile("utf8"), name);
  assert.deepEqual(calls[0].size, { width: 16, height: 16 });
  assert.equal(calls[0].fit, "contain");
  assert.equal(calls[0].isBackground, true);
  assert.equal(row(name).d0, icon);
  assert.equal(row(name).p0, null);
  const first = { release: t.mock.fn() };
  calls[0].finish({ kind: "picture", image: first });
  await until(() => row(name).p0 === first);
  assert.equal(calls.length, 1);

  await act(async () => {
    await writeFile(join(home, "new"), "replacement");
    await rename(join(home, "new"), join(home, name));
    changed("rename", name);
    await cache.preload("");
  });
  assert.equal(row(name).p0, null);
  await until(() => calls.length === 2);
  assert.equal(await calls[1].file.readFile("utf8"), "replacement");
  await act(() => { scale = 1.51; tree.update(show()); });
  assert.equal(calls[1].signal.aborted, true);
  await until(() => calls.length === 3);
  assert.deepEqual(calls[2].size, { width: 25, height: 25 });
  await cache.preload("Study");
  await act(() => browser.update({ path: "Study" }));
  assert.equal(calls[2].signal.aborted, true);
  assert.equal(row(name).p0, null);
  // Both background slots remain occupied until their readers settle.
  assert.equal(calls.length, 3);
  const late = { release: t.mock.fn() };
  calls[1].finish({ kind: "picture", image: late });
  await until(() => calls.length === 4);
  assert.equal(late.release.mock.callCount(), 1);
  assert.equal(await calls[3].file.readFile("utf8"), "study");
  const current = { release: t.mock.fn() };
  calls[3].finish({ kind: "picture", image: current });
  await until(() => row(name).p0 === current);
  calls[2].finish({ kind: "damaged" });
  await until(() => files.every(file => file.fd === -1));
  assert.equal(row(name).p0, current);

  await act(() => { scale = 2; tree.update(show()); });
  assert.equal(row(name).p0, null);
  await until(() => calls.length === 5);
  assert.deepEqual(calls[4].size, { width: 32, height: 32 });
  calls[4].finish({ kind: "damaged" });
  await until(() => files.every(file => file.fd === -1));
  assert.equal(row(name).p0, null);
  assert.equal(row(name).d0.width, 2 * icon.width);
  assert.equal(calls.length, 5);

  await act(() => browser.update({ path: "" }));
  await until(() => calls.length === 6);
  const returned = { release: t.mock.fn() };
  calls[5].finish({ kind: "picture", image: returned });
  await until(() => row(name).p0 === returned);
  // Table includes the preceding row. Neither the PDF nor GIF is decoded.
  await act(() => list().onRange(5, 6));
  assert.equal(row(name).p0, null);
  assert.equal(calls.length, 6);
  assert.equal(returned.release.mock.callCount(), 0);
  await act(() => list().onRange(0, 2));
  await until(() => calls.length === 7);
  await act(() => tree.unmount());
  tree = undefined;
  assert.equal(calls[6].signal.aborted, true);
  const retired = { release: t.mock.fn() };
  calls[6].finish({ kind: "picture", image: retired });
  await until(() => retired.release.mock.callCount() === 1);
  assert.ok(files.every(file => file.fd === -1));
});

for (const width of [980, 680]) {
  test(`List at ${width} pt keeps names and selection while a sort waits, changes, stops and retries`,
    t => checkListOrder(t, width));
}

async function checkListOrder(t, width) {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  t.mock.method(native, "publishCommands", () => {});
  const home = await mkdtemp(join(dir, "order-"));
  await mkdir(join(home, "Notes"));
  const selected = "Map 11.pdf";
  const missing = "Unmeasured.zip";
  for (const [key, size, time] of [
    ["Empty.md", 0, 1], ["Map 2.pdf", 5, 2], ["Map 10.pdf", 5, 2], [selected, 4, 3], [missing, 8, 4],
  ]) {
    await writeFile(join(home, key), "x".repeat(size));
    await utimes(join(home, key), time, time);
  }
  await utimes(join(home, "Notes"), 0, 0);
  let change, tree;
  t.mock.method(fs, "watch", (_, options, receive) => {
    change = receive;
    return { close() {}, on() {} };
  });
  const gate = Promise.withResolvers();
  const refresh = Promise.withResolvers();
  let isRefreshing = false, waiting = false;
  const lstat = promises.lstat;
  let blocked = false, unreadable = true;
  t.mock.method(promises, "lstat", async (path, options) => {
    if (isRefreshing && Buffer.isBuffer(path) && path.toString().endsWith("/Empty.md")) {
      waiting = true;
      await refresh.promise;
    }
    if (Buffer.isBuffer(path) && path.toString().endsWith("/" + missing)) {
      blocked = true;
      await gate.promise;
      if (unreadable) throw new Error("No reading");
    }
    return lstat(path, options);
  });
  syncBuiltinESMExports();
  const cache = new FolderCache(home);
  const reads = t.mock.method(cache, "observeDetails");
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  browser.update({ selected: [selected] });
  t.after(async () => {
    gate.resolve();
    refresh.resolve();
    await act(() => tree?.unmount());
    browser.finish("closed");
    cache.close();
    db.raw.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  const table = () => tree.root.findByType(Table).props;
  const toolbar = () => tree.root.findByType(FilesToolbar).props;
  const list = () => tree.root.find(node => node.type === "tlist" && node.props.testID === "files-table-list").props;
  const row = key => list().items.find(item => item.key === key);
  const names = () => list().items.map(item => item.key);
  const until = async ready => {
    for (let n = 0; !ready() && n < 250; n++) await act(async () => { await delay(5); });
    assert.ok(ready(), String(toolbar().subtitle));
  };
  const heading = column => tree.root.findByProps({ testID: "files-table-h-" + column }).props;
  const click = column => act(() => heading(column).onPress());
  await cache.preload("");
  await act(() => {
    tree = create(createElement(FolderCacheContext.Provider, { value: cache },
      createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { width, testID: "files" }))));
  });
  const initial = ["Notes", "Empty.md", "Map 2.pdf", "Map 10.pdf", selected, missing];
  assert.deepEqual(names(), initial);
  assert.deepEqual(table().columns.map(c => [c.id, c.width, !!c.isSortable]),
    [["name", undefined, true], ["modified", 123, true], ["size", 79, true], ["kind", 82, false]]);
  assert.equal(reads.mock.callCount(), 0);
  await act(() => list().onRange(0, 2));
  await until(() => row("Empty.md").c2 === "0 bytes");
  assert.equal(reads.mock.callCount(), 2);
  assert.equal(row("Notes").c2, "—");
  assert.equal(row(selected).c1, "");
  assert.equal(row(selected).c3, "PDF");
  await click("size");
  await until(() => blocked);
  assert.deepEqual(names(), initial);
  assert.equal(table().sort.column, "name");
  assert.equal(heading("size")["aria-sort"], "none");
  assert.equal(heading("name")["aria-sort"], "ascending");
  assert.equal(String(toolbar().subtitle), "Sorting by size…");
  gate.resolve();
  await until(() => table().sort.column === "size");
  assert.deepEqual(names(), ["Map 2.pdf", "Map 10.pdf", selected, "Empty.md", "Notes", missing]);
  assert.equal(heading("size")["aria-sort"], "descending");
  assert.equal(heading("name")["aria-sort"], "none");
  assert.equal(row(missing).c2, "Unknown");
  assert.equal(String(toolbar().subtitle), "Some details unavailable");
  assert.equal(row(selected).isSelected, true);
  assert.equal(table().reveal, selected);
  const count = reads.mock.callCount();
  await click("size");
  assert.deepEqual(names(), ["Empty.md", selected, "Map 2.pdf", "Map 10.pdf", "Notes", missing]);
  await click("modified");
  assert.deepEqual(names(), [selected, "Map 2.pdf", "Map 10.pdf", "Empty.md", "Notes", missing]);
  assert.equal(row(selected).isSelected, true);
  await act(() => toolbar().onSearch("map"));
  assert.deepEqual(names(), [selected, "Map 2.pdf", "Map 10.pdf"]);
  assert.doesNotMatch(String(toolbar().subtitle), /unavailable/);
  await click("modified");
  assert.equal(heading("modified")["aria-sort"], "ascending");
  assert.deepEqual(names(), ["Map 2.pdf", "Map 10.pdf", selected]);
  await act(() => toolbar().onSearch(""));
  // Search clears the selection. Select again before sorting and editing.
  assert.deepEqual(table().selected, []);
  await act(() => table().onSelectionChange([selected]));
  await click("size");
  assert.equal(reads.mock.callCount(), count);
  assert.equal(browser.get().direction, "ascending");
  await writeFile(join(home, selected), "now largest");
  await act(() => change("change", selected));
  assert.equal(table().sort.column, "name");
  await until(() => table().sort.column === "size");
  assert.equal(names()[0], selected);
  assert.equal(row(selected).isSelected, true);
  assert.equal(row(selected).c2, "11 bytes");
  await act(() => change("change", null));
  assert.equal(table().sort.column, "name");
  assert.match(String(toolbar().subtitle), /Sort stopped/);
  await until(() => !!cache.get(""));
  unreadable = false;
  await click("size");
  await until(() => table().sort.column === "size");
  assert.equal(row(missing).c2, "8 bytes");
  assert.equal(names()[1], missing);
  const grid = tree.root.findByProps({ role: "grid" });
  await act(() => grid.props.onKeyDown({ key: "ArrowDown" }));
  assert.deepEqual(table().selected, [missing]);
  await click("name");
  assert.deepEqual(names(), initial);
  assert.equal(row(missing).isSelected, true);
  await until(() => row("Empty.md").c2 === "0 bytes");
  isRefreshing = true;
  await writeFile(join(home, "Empty.md"), "new");
  await act(() => change("change", "Empty.md"));
  await until(() => waiting);
  await until(() => row("Empty.md").c2 === "…");
  refresh.resolve();
  await until(() => row("Empty.md").c2 === "3 bytes");
  await click("name");
  assert.equal(table().sort.direction, "descending");
  assert.equal(browser.get().direction, "descending");
}
