import assert from "node:assert/strict";
import { mkdir, mkdtemp, open as openFile, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";

// Keep Kit's reconciler, window, command and input handlers, the Files
// session, the real folder read and the choice checks in a single bundle.
test("a Files session serves the chooser without a browser or a saved window", { timeout: 10000 }, async t => {
  const app = fileURLToPath(new URL("..", import.meta.url));
  const root = join(app, "../../build");
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "files-dialog-"));
  const home = join(dir, "Home");
  await mkdir(join(home, "Documents"), { recursive: true });
  await mkdir(join(home, "Projects/Documents"), { recursive: true });
  await writeFile(join(home, "note.txt"), "note");
  await writeFile(join(home, "other.txt"), "other");
  await writeFile(join(home, "Documents/Card.pdf"), "card");
  await writeFile(join(home, "Documents/Map.png"), "picture");
  t.after(() => rm(dir, { recursive: true, force: true }));
  const bundle = join(dir, "dialogs.mjs");
  await build({
    stdin: {
      contents: `export { startFiles } from "./src/startFiles.tsx";
        export { FilesWindows } from "./src/windowState.ts";
        export { LiveDb } from "@rouge-kit/live-query";`,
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
    plugins: [styleCompilerEsbuild(), {
      name: "dialog-services",
      setup(b) {
        b.onResolve({ filter: /^@rouge-kit\/system$/ }, ({ importer }) =>
          importer.endsWith("/useStandardFolders.ts") ? { path: "roles", namespace: "test" } : undefined);
        b.onLoad({ filter: /^roles$/, namespace: "test" }, () => ({
          contents: `export const folders = { standard: {} };
            export const useSystemValue = () => ({ kind: "value", value: { documents: "Projects/Documents" } });`,
        }));
        // The system decoder is absent. Kit still opens the file and reads its pages.
        b.onResolve({ filter: /^@rouge-kit\/pictures$/, namespace: "file" }, () => ({ path: "pictures", namespace: "test" }));
        b.onLoad({ filter: /^pictures$/, namespace: "test" }, () => ({
          resolveDir: app,
          contents: `export * from "@rouge-kit/pictures";
            export async function readPicture({ page, formats }) {
              if (!formats.includes("pdf")) { return { kind: "unsupported" }; }
              return { kind: "picture", format: "pdf", page, pages: 3, original: { width: 600, height: 800, unit: "points" },
                image: { width: 1, height: 1, toJSON: () => ({ pixels: page }), release() {} } };
            }`,
        }));
      },
    }],
  });
  const { startFiles, FilesWindows, LiveDb } = await import(pathToFileURL(bundle).href);
  const ops = [];
  let send, server, stopped = false;
  const previous = globalThis.__kitHost, windowless = process.env.KIT_WINDOWLESS;
  process.env.KIT_WINDOWLESS = "1";
  globalThis.__kitHost = {
    isCommandLogo() { return true; },
    connect(listener) { send = event => listener(JSON.stringify(event)); },
    apply(batch) { ops.push(...JSON.parse(batch).ops); },
    request() { return "null"; },
    dropBytes() {},
  };
  t.after(() => {
    if (!stopped) send?.({ t: "closing", reason: "quit" });
    globalThis.__kitHost = previous;
    if (windowless === undefined) delete process.env.KIT_WINDOWLESS;
    else process.env.KIT_WINDOWLESS = windowless;
  });
  const db = await LiveDb.open(":memory:");
  const windows = new FilesWindows(db);
  const identified = byte => ({ kind: "identified", identity: Buffer.of(byte) });
  const identify = async (_, names) => ({
    directory: identified(1),
    entries: names.map(name => name === "what?.txt" || name === "con.txt" ? { kind: "missing" } : identified(2)),
  });
  const { cache } = await startFiles(home, db, undefined, identify, undefined, undefined, adapter => {
    assert.equal(ops.length, 0);
    server = adapter;
    return () => { stopped = true; };
  });
  assert.deepEqual(server.serves, ["openFiles", "openSeveralFiles", "save", "filters"]);
  assert.deepEqual(windows.keys(), []);
  const until = async ready => {
    for (let i = 0; !ready() && i < 150; i++) await delay(10);
    assert.ok(ready());
  };
  const control = suffix => ops.findLast(op => op[0] === "c" && op[3].id === "file-dialog-" + suffix)?.[1];
  const roots = () => ops.filter(op => op[0] === "c" && op[2] === "window");
  const parent = { handle: "asking-window" };
  const base = { app: { name: "Mail" }, parent, isModal: true, filters: [] };
  const pins = [];
  const choice = {};
  const turn = {
    signal: new AbortController().signal,
    pinChoice: async picked => { pins.push(picked); return { kind: "pinned", choice }; },
    releaseChoice: () => {},
  };
  const save = server.choose({ ...base, id: "one", kind: "save", folder: join(home, "Documents"), name: "Card.pdf" }, turn);

  const property = (id, key) => {
    const latest = ops.findLast(op => op[1] === id && (op[0] === "c" || (op[0] === "u" && key in op[2])));
    return latest && (latest[0] === "c" ? latest[3] : latest[2])[key];
  };
  const enabled = suffix => control(suffix) && !property(control(suffix), "disabled");
  const key = (root, key) => send({ t: "keydown", root, id: control("table"), key });
  const lookingAt = name => property(control("quick-look-name"), "text") === name;
  const removed = id => ops.some(op => op[0] === "d" && op[2] === id);
  const text = string => ops.some(op => {
    const props = op[0] === "u" ? op[2] : op[0] === "c" ? op[3] : undefined;
    return props?.text?.replace(/[\u2066-\u2069]/gu, "") === string;
  });
  const shown = root => send({ t: "windowshown", root, ms: 1, shown: "display" });
  const press = (root, id, early) => send({ t: "press", root, id, early });
  // The host has no layout. Tell Quick Look the space between the bars
  // and the width across the window. Its overlay exists even while reading.
  const showPreview = async (root, name, button) => {
    const from = ops.length;
    const previous = control("quick-look");
    if (button) {
      press(root, button);
    } else {
      key(root, " ");
    }
    const overlay = () => ops.slice(from).find(op => op[0] === "c" && op[3].overlay?.within?.startsWith("quick-look"));
    await until(overlay);
    const measured = ops.slice(from).filter(op => op[0] === "u" && op[2].follows_size);
    assert.equal(measured.length, 2);
    for (const [, id] of measured) {
      send({ t: "size", root, id, w: 800, h: 440 });
    }
    if (name) {
      await until(() => control("quick-look") !== previous && lookingAt(name));
    }
    return overlay()[1];
  };
  const submit = (root, v) => send({ t: "submit", root, id: control("name"), v });
  const rejectedName = async reason => {
    await until(() => property(control("name"), "invalid"));
    assert.equal(property(control("name"), "description"), reason);
    const focus = ops.findLast(op => op[0] === "ff");
    assert.equal(focus[1], control("name-control"));
    send({ t: "focusedfirst", ask: focus[2], found: true });
    assert.ok(enabled("save"));
  };
  const checkSize = (root, size, minimum = size) => {
    const current = property(root, "window");
    assert.deepEqual(current.size, size);
    assert.deepEqual(current.min_size, minimum);
    assert.equal(current.parent, parent.handle);
    assert.equal(current.modal, true);
  };
  await until(() => enabled("save"));
  const [saveWindow] = roots();
  const saveRoot = saveWindow[1], saveID = control("save");
  const details = saveWindow[3].window;
  assert.deepEqual(details.size, [440, 175]);
  checkSize(saveRoot, [440, 175]);
  assert.equal(details.restorable, false);
  assert.ok(text("Home / Documents"), "the current Documents is distinct from the redirected shortcut");
  press(saveRoot, saveID);
  shown(saveRoot);
  press(saveRoot, saveID, "focus");
  await delay(15);
  assert.equal(control("replace"), undefined);
  assert.deepEqual(pins, []);
  const field = control("name");
  send({ t: "input", root: saveRoot, id: field, v: ".", seq: 1 });
  submit(saveRoot, ".");
  await rejectedName("Choose a name other than “.” or “..”.");
  send({ t: "input", root: saveRoot, id: field, v: "bad/name", seq: 2 });
  await until(() => !property(field, "invalid"));
  assert.ok(enabled("save"));
  press(saveRoot, saveID);
  await rejectedName("A name can’t contain a slash (/).");
  send({ t: "focus", root: saveRoot, id: field, on: true });
  await until(() => control("name-error"));
  const bubble = control("name-error");
  assert.equal(property(bubble, "overlay").anchor, "file-dialog-name");
  send({ t: "focus", root: saveRoot, id: field, on: false });
  await until(() => removed(bubble));
  assert.ok(property(field, "invalid"));
  checkSize(saveRoot, [440, 175]);
  const tooLong = "😀".repeat(64);
  send({ t: "input", root: saveRoot, id: field, v: tooLong.slice(2), seq: 3 });
  await until(() => !property(field, "invalid"));
  send({ t: "input", root: saveRoot, id: field, v: tooLong, seq: 4 });
  submit(saveRoot, tooLong);
  await rejectedName("Choose a shorter name.");
  assert.deepEqual(pins, []);
  assert.equal(control("replace"), undefined);
  checkSize(saveRoot, [440, 175]);
  send({ t: "input", root: saveRoot, id: field, v: "Card.pdf", seq: 5 });
  await until(() => !property(field, "invalid"));
  checkSize(saveRoot, [440, 175]);
  assert.equal(control("name"), field);
  const open = server.choose({ ...base, id: "two", kind: "open", picks: "files", allowsSeveral: true }, turn);
  const row = name => ops.findLast(op => op[0] === "rd" && op[4].some(item => item.key === name));
  await until(() => row("note.txt"));
  const openWindow = roots()[1];
  const openRoot = openWindow[1];
  assert.deepEqual(openWindow[3].window.size, [980, 600]);
  checkSize(openRoot, [980, 600], [680, 360]);
  assert.notEqual(openWindow[3].window.id, details.id);
  assert.deepEqual(server.active(), [
    { id: "one", isWaitingForPerson: true }, { id: "two", isWaitingForPerson: false },
  ]);
  shown(openRoot);
  send({ t: "row", root: openRoot, id: row("note.txt")[1], key: "note.txt", action: 0 });
  await until(() => enabled("open"));

  // Space and the list arrows compare one of several attachments. No
  // action in the panel may launch another app or change the pinned set.
  send({ t: "row", root: openRoot, id: row("other.txt")[1], key: "other.txt", action: 0, cmd: true });
  await until(() => text("2 items selected"));
  const firstPanel = await showPreview(openRoot, "note.txt");
  assert.equal(control("quick-look-open"), undefined);
  assert.ok(!property(control("cancel"), "cancel_action"));
  key(openRoot, "ArrowDown");
  await until(() => lookingAt("other.txt"));
  key(openRoot, "ArrowUp");
  await until(() => lookingAt("note.txt"));
  assert.deepEqual(pins, []);
  press(saveRoot, saveID);
  await until(() => control("replace-confirm"));
  checkSize(saveRoot, [440, 288]);
  checkSize(openRoot, [980, 600], [680, 360]);
  assert.ok(text("“Card.pdf” already exists in Home / Documents. Replacing it will erase its current contents."));
  const replace = control("replace-confirm");
  press(saveRoot, replace, "repeat");
  assert.deepEqual(pins, []);
  press(saveRoot, replace);
  assert.deepEqual(await save, { kind: "chosen", choice, filter: undefined });
  assert.deepEqual(server.active(), [{ id: "two", isWaitingForPerson: true }]);
  assert.equal(Buffer.from(pins[0].folder).toString(), join(home, "Documents"));
  assert.equal(Buffer.from(pins[0].items[0].name).toString(), "Card.pdf");
  assert.equal(removed(firstPanel), false);
  send({ t: "key", root: openRoot, key: "Escape" });
  await until(() => removed(firstPanel));
  assert.equal(property(control("cancel"), "cancel_action"), true);
  assert.deepEqual(server.active(), [{ id: "two", isWaitingForPerson: true }]);
  press(openRoot, control("open"));
  assert.deepEqual(await open, { kind: "chosen", choice, filter: undefined });
  assert.deepEqual(pins[1].items.map(item => Buffer.from(item.name).toString()), ["note.txt", "other.txt"]);
  assert.deepEqual(windows.keys(), []);

  // Browse and simplify on the same native surface, with a live folder
  // selection. Saving after collapse must still refer to the visible name.
  const folderSave = server.choose({ ...base, kind: "save", id: "three", name: "note.txt" }, turn);
  await until(() => roots().length === 3 && enabled("save"));
  const third = roots()[2][1];
  shown(third);
  const browse = control("browse");
  press(third, browse);
  await until(() => control("toolbar-simplify") && row("Documents"));
  checkSize(third, [980, 600], [680, 360]);
  send({ t: "windowresized", root: third, width: 840, height: 520 });
  await until(() => property(third, "window").size[0] === 840);
  // Save follows one selection without editing the name. Space, the
  // overlay dismissal and a lost file selection each close only the panel.
  send({ t: "row", root: third, id: row("note.txt")[1], key: "note.txt", action: 0 });
  await until(() => enabled("toolbar-quick-look"));
  const secondPanel = await showPreview(third, "note.txt", control("toolbar-quick-look"));
  assert.equal(control("quick-look-open"), undefined);
  key(third, "ArrowDown");
  await until(() => lookingAt("other.txt"));
  assert.ok(row("other.txt")[4].some(item => item.key === "other.txt" && item.isSelected));
  assert.ok(!property(control("cancel"), "cancel_action"));
  key(third, " ");
  await until(() => removed(secondPanel));
  const nextPanel = await showPreview(third, "other.txt");
  send({ t: "dismiss", root: third, id: nextPanel });
  await until(() => removed(nextPanel));
  assert.equal(property(control("cancel"), "cancel_action"), true);
  const lastPanel = await showPreview(third, "other.txt");
  send({ t: "row", root: third, id: row("Documents")[1], key: "Documents", action: 0 });
  await until(() => removed(lastPanel));
  assert.equal(pins.length, 2);
  await until(() => row("Documents")[4].some(item => item.key === "Documents" && item.isSelected));
  assert.ok(text("Open Folder"));
  press(third, control("toolbar-simplify"));
  await until(() => control("browse") !== browse);
  checkSize(third, [440, 175]);
  // A drag on the compact form must not overwrite the person's Browse size.
  send({ t: "windowresized", root: third, width: 500, height: 200 });
  const compact = control("browse");
  press(third, compact);
  await until(() => property(third, "window").size[0] === 840);
  checkSize(third, [840, 520], [680, 360]);
  press(third, control("toolbar-simplify"));
  await until(() => control("browse") !== compact);
  checkSize(third, [440, 175]);
  assert.equal(roots().length, 3);
  assert.equal(server.active()[0].isWaitingForPerson, true);
  press(third, control("save"));
  await until(() => control("replace-confirm") !== replace);
  press(third, control("replace-confirm"));
  assert.deepEqual(await folderSave, { kind: "chosen", choice, filter: undefined });
  assert.equal(Buffer.from(pins[2].folder).toString(), home);
  assert.equal(Buffer.from(pins[2].items[0].name).toString(), "note.txt");

  const canceled = server.choose({ ...base, kind: "save", id: "four", folder: join(home, "Projects/Documents") }, turn);
  await until(() => roots().length === 4 && control("destination"));
  checkSize(roots()[3][1], [440, 223]);
  assert.ok(text("Home / Projects / Documents"));
  press(roots()[3][1], control("cancel"), "focus");
  assert.deepEqual(await canceled, { kind: "canceled" });
  assert.equal(pins.length, 3);
  assert.deepEqual(server.active(), []);
  assert.deepEqual(windows.keys(), []);

  // A read arriving after navigation must be closed, even if the same
  // picture is selected again on Back and the request id has been reused.
  const late = Promise.withResolvers();
  const acquire = t.mock.method(cache, "openForQuickLook", () => late.promise);
  const again = server.choose({ ...base, id: "two", kind: "open", picks: "files", allowsSeveral: false,
    folder: join(home, "Documents") }, turn);
  await until(() => row("Map.png"));
  const fifth = roots()[4][1];
  shown(fifth);
  send({ t: "row", root: fifth, id: row("Map.png")[1], key: "Map.png", action: 0 });
  await until(() => enabled("toolbar-quick-look"));
  assert.equal(acquire.mock.callCount(), 0);
  const previousPanel = control("quick-look");
  const pending = await showPreview(fifth);
  await until(() => acquire.mock.callCount() === 1);
  const [folder, entry, signal] = acquire.mock.calls[0].arguments;
  assert.deepEqual([folder, entry.name], ["Documents", "Map.png"]);
  assert.equal(control("quick-look"), previousPanel);
  send({ t: "key", root: fifth, key: "ArrowUp", cmd: true });
  await until(() => signal.aborted && removed(pending));
  const beforeBack = row("Map.png");
  press(fifth, control("toolbar-back"));
  await until(() => row("Map.png") !== beforeBack && row("Map.png")[4].some(item => item.key === "Map.png" && item.isSelected));
  const close = t.mock.fn(async () => {});
  late.resolve({ close });
  await until(() => close.mock.callCount() === 1);
  assert.equal(control("quick-look"), previousPanel);
  assert.equal(acquire.mock.callCount(), 1);
  acquire.mock.restore();
  press(fifth, control("cancel"));
  assert.deepEqual(await again, { kind: "canceled" });
  assert.equal(pins.length, 3);
  // Projects contains only a directory, so no native filter matcher is needed.
  const filtered = server.choose({ ...base, kind: "save", id: "six", folder: join(home, "Projects"),
    filters: [{ name: "Text", kinds: [], patterns: ["*.txt"] }] }, turn);
  await until(() => roots().length === 6 && control("filter") && !property(roots()[5][1], "window").loading);
  const sixth = roots()[5][1];
  shown(sixth);
  submit(sixth, "");
  await rejectedName("Enter a name.");
  checkSize(sixth, [440, 211]);
  send({ t: "input", root: sixth, id: control("name"), v: "Documents", seq: 1 });
  await until(() => !property(control("name"), "invalid"));
  const previousRow = row("Documents");
  press(sixth, control("browse"));
  await until(() => row("Documents") !== previousRow);
  submit(sixth, "Documents");
  await rejectedName("Choose a name that isn’t already in use.");
  checkSize(sixth, [980, 600], [680, 360]);
  send({ t: "row", root: sixth, id: row("Documents")[1], key: "Documents", action: 0 });
  await until(() => row("Documents")[4].some(item => item.key === "Documents" && item.isSelected));
  press(sixth, control("save"));
  await until(() => enabled("toolbar-back") && enabled("save") && !property(control("name"), "invalid"));
  assert.equal(pins.length, 3);
  const opened = row("Documents");
  press(sixth, control("toolbar-back"));
  await until(() => row("Documents") !== opened && enabled("save"));
  assert.ok(!property(control("name"), "invalid"));
  press(sixth, control("cancel"));
  assert.deepEqual(await filtered, { kind: "canceled" });

  const checking = Promise.withResolvers();
  const failed = server.choose({ ...base, id: "seven", kind: "save", name: "note.txt" },
    { ...turn, pinChoice: () => checking.promise });
  await until(() => roots().length === 7 && enabled("save"));
  const seventh = roots()[6][1];
  shown(seventh);
  const previousReplace = control("replace-confirm");
  press(seventh, control("save"));
  await until(() => control("replace-confirm") !== previousReplace);
  press(seventh, control("replace-confirm"));
  await until(() => text("Checking…") && !enabled("save"));
  checking.resolve({ kind: "noAnswer" });
  await until(() => text("The disk didn’t respond. Try again.") && enabled("save"));
  send({ t: "focus", root: seventh, id: control("name"), on: true });
  send({ t: "focus", root: seventh, id: control("name"), on: false });
  await new Promise(setImmediate);
  assert.ok(!property(control("name"), "invalid"));
  const notice = ops.findLast(op => op[0] === "c" && op[3].role === "alert")[1];
  assert.equal(property(notice, "text"), "The disk didn’t respond. Try again.");
  assert.equal(removed(notice), false);
  checkSize(seventh, [440, 197]);
  press(seventh, control("cancel"));
  assert.deepEqual(await failed, { kind: "canceled" });

  // Only the disk rejects these spellings. Keep the draft but retire the
  // field error on edit and on leaving the folder, even on a cached Back.
  const draft = () => {
    const field = control("name");
    return ops.findLast(op => op[0] === "v" && op[1] === field)?.[2];
  };
  const refuse = t.mock.fn(async () => ({ kind: "nameRefused", items: [0] }));
  const refused = server.choose({ ...base, id: "name", kind: "save", name: "what?.txt" }, { ...turn, pinChoice: refuse });
  await until(() => roots().length === 8 && enabled("save"));
  const eighth = roots().at(-1)[1];
  shown(eighth);
  submit(eighth, "what?.txt");
  await rejectedName("Choose a name Windows can use on this disk.");
  checkSize(eighth, [440, 175]);
  assert.equal(draft(), "what?.txt");
  send({ t: "input", root: eighth, id: control("name"), v: "con.txt", seq: 1 });
  await until(() => !property(control("name"), "invalid"));
  const homeRow = row("Documents");
  press(eighth, control("browse"));
  await until(() => row("Documents") !== homeRow);
  press(eighth, control("save"));
  await rejectedName("Choose a name Windows can use on this disk.");
  assert.deepEqual(refuse.mock.calls.map(call => call.arguments[0].items[0].name.toString()), ["what?.txt", "con.txt"]);
  checkSize(eighth, [980, 600], [680, 360]);
  send({ t: "row", root: eighth, id: row("Documents")[1], key: "Documents", action: 0 });
  await until(() => row("Documents")[4].some(item => item.key === "Documents" && item.isSelected));
  press(eighth, control("save"));
  await until(() => enabled("toolbar-back") && enabled("save") && !property(control("name"), "invalid"));
  const beforeReturn = row("Documents");
  press(eighth, control("toolbar-back"));
  await until(() => row("Documents") !== beforeReturn && enabled("save"));
  assert.equal(draft(), "con.txt");
  assert.ok(!property(control("name"), "invalid"));
  press(eighth, control("cancel"));
  assert.deepEqual(await refused, { kind: "canceled" });
  assert.equal(refuse.mock.callCount(), 2);

  for (const layout of ["simple", "browse"]) {
    const count = roots().length;
    const pinChoice = t.mock.fn(async () => ({ kind: "pinned", choice }));
    pinChoice.mock.mockImplementationOnce(async () => ({ kind: "noRoom", items: [0] }));
    pinChoice.mock.mockImplementationOnce(async () => ({ kind: "roomUnknown", items: [0] }), 1);
    const retry = server.choose({ ...base, id: layout, kind: "save", name: "note.txt" }, { ...turn, pinChoice });
    await until(() => roots().length > count && enabled("save"));
    const root = roots().at(-1)[1];
    shown(root);
    if (layout === "browse") {
      const previous = row("note.txt");
      press(root, control("browse"));
      await until(() => row("note.txt") !== previous);
      send({ t: "row", root, id: row("note.txt")[1], key: "note.txt", action: 0 });
      await until(() => row("note.txt")[4].some(item => item.key === "note.txt" && item.isSelected));
    }
    const replaceOnce = async attempts => {
      const previous = control("replace-confirm");
      press(root, control("save"));
      await until(() => control("replace-confirm") !== previous);
      assert.equal(pinChoice.mock.callCount(), attempts);
      press(root, control("replace-confirm"));
    };
    const alert = () => ops.findLast(op => op[0] === "c" && op[3].role === "alert")[1];
    for (const [attempts, message] of ["Not enough space. Try another disk.", "Can’t check free space. Try again."].entries()) {
      await replaceOnce(attempts);
      await until(() => property(alert(), "text") === message && enabled("save"));
      send({ t: "focuswithin", root, id: control("name-control"), on: true });
      send({ t: "focus", root, id: control("name"), on: true });
      send({ t: "focus", root, id: control("name"), on: false });
      await new Promise(setImmediate);
      assert.equal(removed(alert()), false);
      assert.equal(property(alert(), "text"), message);
      assert.ok(!property(control("name"), "invalid"));
      assert.equal(draft(), "note.txt");
      assert.equal(await readFile(join(home, "note.txt"), "utf8"), "note");
      assert.deepEqual(server.active(), [{ id: layout, isWaitingForPerson: true }]);
      if (layout === "simple") {
        checkSize(root, [440, 197]);
      }
    }
    await replaceOnce(2);
    assert.deepEqual(await retry, { kind: "chosen", choice, filter: undefined });
    assert.equal(pinChoice.mock.callCount(), 3);
  }

  // Two windows look at the same PDF. Only the first shows thumbnails,
  // including when its panel is opened again.
  const nextPicture = Promise.withResolvers();
  const read = t.mock.method(cache, "openForQuickLook", (_, entry) =>
    entry.name === "Map.png" ? nextPicture.promise : openFile(join(home, "Documents/Card.pdf"), "r"));
  const selected = () => row("Card.pdf")[4].find(item => item.isSelected)?.key;
  const previewPDF = async id => {
    const before = row("Card.pdf");
    const request = server.choose({ ...base, id, kind: "open", picks: "files", allowsSeveral: false,
      folder: join(home, "Documents") }, turn);
    await until(() => row("Card.pdf") !== before);
    const root = roots().at(-1)[1];
    shown(root);
    send({ t: "row", root, id: row("Card.pdf")[1], key: "Card.pdf", action: 0 });
    await until(() => selected() === "Card.pdf");
    const panel = await showPreview(root, "Card.pdf");
    const toggle = control("quick-look-thumbnails-button");
    assert.equal(property(toggle, "checked"), false);
    return { root, request, panel, toggle, cancel: control("cancel") };
  };
  const first = await previewPDF("first-pdf");
  const pages = control("quick-look-pages");
  const page = () => property(control("quick-look-size"), "text");
  assert.equal(page(), "Page 1 of 3");
  // Send the keys to the table and report where Kit scrolled the PDF.
  for (const [arrow, number] of [["PageDown", 2], ["PageUp", 1]]) {
    const start = ops.length;
    key(first.root, arrow);
    const scroll = () => ops.slice(start).find(op => op[0] === "s" && op[1] === pages);
    await until(scroll);
    send({ t: "scroll", root: first.root, id: pages, x: 0, y: scroll()[3] });
    await until(() => page() === `Page ${number} of 3`);
    assert.equal(selected(), "Card.pdf");
  }
  press(first.root, first.toggle);
  await until(() => control("quick-look-thumbnails"));
  const thumbnails = control("quick-look-thumbnails");
  key(first.root, " ");
  await until(() => removed(first.panel));
  const reopened = await showPreview(first.root, "Card.pdf");
  const kept = control("quick-look-thumbnails-button");
  assert.equal(property(kept, "checked"), true);
  assert.notEqual(control("quick-look-thumbnails"), thumbnails);
  const second = await previewPDF("second-pdf");
  assert.equal(property(kept, "checked"), true);

  // The previous picture stays until the next file has an answer.
  key(second.root, "ArrowDown");
  await until(() => read.mock.calls.at(-1).arguments[1].name === "Map.png");
  assert.equal(selected(), "Map.png");
  assert.equal(removed(second.panel), false);
  assert.ok(lookingAt("Card.pdf"));
  nextPicture.reject(new Error("No picture"));
  await until(() => lookingAt("Map.png"));
  for (const { root, request, cancel } of [second, first]) {
    send({ t: "key", root, key: "Escape" });
    await until(() => property(cancel, "cancel_action"));
    press(root, cancel);
    assert.deepEqual(await request, { kind: "canceled" });
  }
  assert.ok(removed(reopened));
  send({ t: "closing", reason: "quit" });
  assert.equal(stopped, true);
});
