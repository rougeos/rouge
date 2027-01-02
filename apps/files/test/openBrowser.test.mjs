import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, beforeEach, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement, useEffect, useState } from "react";
import { act, create } from "react-test-renderer";
import { installIconHost } from "./iconHost.mjs";

installIconHost();

// Open on the real browser and its controllers, through @rouge-kit/apps to a host that records.
const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-open-browser-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "open.mjs");
await build({
  stdin: {
    contents: `export { Files } from "./src/files.tsx";
      export { FilesWindowContext } from "./src/useWindowState.ts";
      export { FolderCacheContext } from "./src/useFolder.ts";
      export { FilesWindows } from "./src/windowState.ts";
      export { BROWSER_MENUS, Open, OpenWith } from "./src/commands.ts";
      export { openChosen, readQuestion } from "../../desktop/apps/open-with/src/openWithFlow.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesToolbar } from "./src/filesToolbar.tsx";
      export { CommandWindow } from "@rouge-kit/commands";
      export { fake, Fakes, native } from "@rouge-kit/react";
      export { OpenWithFiles } from "@rouge-kit/open-with";
      export { useOpenWithFiles } from "../../desktop/apps/open-with/src/useOpenWithFiles.ts";
      export { Button, ContextMenu, Dialog, EmptyState, IconGrid, List, Sidebar, Table } from "@rouge-kit/components";`,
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
  Files, FilesWindowContext, FilesWindows, FolderCacheContext, BROWSER_MENUS, Open, OpenWith, openChosen, readQuestion, LiveDb,
  FilesToolbar, CommandWindow, Button, ContextMenu, Dialog, EmptyState, IconGrid, List, Sidebar, Table, native,
  fake, Fakes, OpenWithFiles, useOpenWithFiles,
} = await import(pathToFileURL(bundle).href);

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
// The host the icons are drawn by. Each test adds what records.
const drawing = globalThis.__kitHost;
// The desktop's dialog is its own to check (open_with_files.py). Here: what it is given, and what is
// made of what it says.
const ASKING = [fake(useOpenWithFiles, () => ({ asked: undefined, open: () => {}, cancel: () => {} }))];
after(() => { delete globalThis.IS_REACT_ACT_ENVIRONMENT; });
beforeEach(t => {
  t.mock.method(native, "publishCommands", () => {});
  t.mock.method(native, "reveal", () => {});
  t.mock.method(native, "focus", () => {});
  t.mock.method(native, "focusFirst", async () => true);
  t.mock.method(native, "hasSystemMenus", () => false);
});

async function preview(t, screen = Actions.render()) {
  let tree;
  t.after(async () => {
    await act(() => tree?.unmount());
  });
  await act(() => {
    tree = create(screen, {
      createNodeMock: node => /^files-((table|icons|columns-\d+)(-edit|-pane)?|name-control)$/.test(node.props.testID)
        ? { id: node.props.testID } : null,
    });
  });
  const { registry } = tree.root.findByType(CommandWindow).props;
  const focusPane = name => {
    const pane = tree.root.findByProps({ name, isFocusScope: true });
    const scope = pane.find(node => typeof node.type === "string" && node.props.onFocusWithin);
    return act(() => scope.props.onFocusWithin(true));
  };
  await focusPane("table");
  const key = async (key, mod = false) => {
    let ran;
    await act(() => {
      ran = registry.key({ key, cmd: mod, ctrl: mod && registry.platform === "other", alt: false, shift: mod });
    });
    return ran;
  };
  const host = testID => tree.root.find(node => typeof node.type === "string" && node.props.testID === testID).props;
  const field = () => tree.root.find(node => typeof node.type === "string" && node.props.testID?.endsWith("-edit")).props;
  const table = () => tree.root.findByType(Table).props;
  const focusedFirst = () => native.focusFirst.mock.calls.map(call => call.arguments[0].id);
  return {
    table, field, host, focus: native.focus, registry, focusPane,
    sidebar: () => tree.root.findByType(Sidebar).props,
    // Every column has a menu: the one of the window's folder has its list take the keyboard.
    menu: () => {
      const menus = tree.root.findAllByType(ContextMenu).filter(menu => menu.props.testID.endsWith("-context"));
      return (menus.find(menu => menu.findAllByType(List).some(list => list.props.shouldAutoFocus)) ?? menus[0]).props;
    },
    sidebarMenu: () => tree.root.findAllByType(ContextMenu).find(menu => menu.props.testID === "files-sidebar-folder-menu").props,
    all: type => tree.root.findAllByType(type),
    hasHost: testID => tree.root.findAll(node => typeof node.type === "string" && node.props.testID === testID).length > 0,
    recoveryActions: () => tree.root.findAllByType(EmptyState)
      .flatMap(state => state.findAllByType(Button).map(button => button.props.testID)),
    pressRecovery: id => act(() => {
      const button = host(id);
      button.onFocus();
      button.onPress();
    }),
    toggleSidebar: () => act(() => host("files-toolbar-sidebar").onPress()),
    switchTo: view => act(() => host(`files-toolbar-view-${view}`).onPress()),
    icons: () => tree.root.findByType(IconGrid).props,
    column: index => tree.root.findAllByType(List).find(node => node.props.testID === `files-columns-${index}`).props,
    focusedPanes: () => focusedFirst().filter(id => !id?.endsWith("-edit")),
    /** How often a field in its row took the focus: as it opened, and each time it was given it back. */
    fieldFocuses: () => focusedFirst().filter(id => id?.endsWith("-edit")).length,
    dialog: () => tree.root.findByType(Dialog).props,
    dialogs: () => tree.root.findAllByType(Dialog),
    toolbar: () => tree.root.findByType(FilesToolbar).props,
    select: (...keys) => act(() => table().onSelectionChange(keys)),
    rename: () => key("Enter"),
    createFolder: () => key("n", true),
    type: text => act(() => field().onChangeText(text)),
    submit: () => act(() => field().onSubmit(field().defaultValue)),
    escape: () => act(() => field().onKeyDown({ key: "Escape" })),
  };
}

async function browserPreview(t, cache, path, disks, isAppWindow = false, fakes = ASKING) {
  const db = await LiveDb.open(":memory:");
  const windows = new FilesWindows(db);
  const browser = windows.open();
  browser.activate();
  browser.update({ path });
  const ui = await preview(t, createElement(Fakes, { fakes }, createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files", disks, isAppWindow })))));
  t.after(() => {
    browser.finish("ended");
    db.raw.close();
  });
  return { windows, browser, ui };
}


const HOME = "/sample/files";
const viewer = Object.freeze({ id: "sample.view", name: "Preview" });
const picture = { name: "Lake.jpg", kind: "file" };
const bytes = { name: "\0ff2e6a7067", label: "\\xFF.jpg", kind: "file" };
const other = { name: "Über “notes” $(x) %f.txt", kind: "file" };
const folder = { name: "Music", kind: "directory" };
const link = { name: "Latest", kind: "symlink" };
const ROWS = [folder, picture, bytes, link, other];
const path = name => Buffer.from(`${HOME}/${name}`);
const delivered = { kind: "delivered", app: viewer };

// What the native module is asked, and what it answers.
function host(t, answer = () => delivered) {
  const sent = [];
  let presses = 0;
  globalThis.__kitHost = {
    ...drawing,
    takePress: () => ({ press: ++presses }),
    OpenRequest: class {
      press(value) { this.kept = value; }
      giveUp() { return [{ kind: "canceled" }]; }
    },
    async openFiles(paths, appId, request) {
      sent.push({ paths, appId, press: request.kept });
      const result = await answer(paths, sent.length);
      return Array.isArray(result) ? result : paths.map(() => result);
    },
  };
  t.after(() => { globalThis.__kitHost = drawing; });
  return sent;
}

async function browser(t, view = "list", { rows = ROWS, home = HOME, within = [], edits, fakes } = {}) {
  let listing = { entries: rows };
  const inner = { entries: within };
  const listeners = new Set();
  const cache = {
    home: home ?? undefined,
    edits,
    get: where => where === "" ? listing : inner,
    subscribe(where, notify) { listeners.add(notify); return () => listeners.delete(notify); },
    preload: async () => {},
    readThumbnail: async () => undefined,
    observeDetails: () => () => {},
  };
  const opened = await browserPreview(t, cache, "", undefined, true, fakes);
  const { ui } = opened;
  if (view !== "list") await ui.switchTo(view);
  const pane = () => view === "list" ? ui.table() : view === "icons" ? ui.icons() : ui.column(0);
  return {
    ...opened,
    pane,
    select: (...keys) => act(() => pane().onSelectionChange(keys)),
    // The table and the grid select the row and open it in the same turn.
    doublePress: key => act(() => { pane().onSelectionChange([key]); pane().onOpen([key]); }),
    keys: (key, more) => act(() => { const isOther = ui.registry.platform === "other";
      assert.equal(ui.registry.key({ key, cmd: !isOther, ctrl: isOther, alt: false, shift: false, ...more }), true, key); }),
    command: () => act(() => { ui.registry.invoke(Open); }),
    menu: (action, ...keys) => act(() => ui.menu().onAction(action, keys)),
    entries: (...keys) => ui.menu().entries(keys).map(item => item.value),
    replace: next => act(() => { listing = { entries: next }; for (const notify of listeners) notify(); }),
    // Open With, while it is drawn.
    asking: () => ui.all(OpenWithFiles)[0]?.props,
    message: () => ui.dialogs().map(dialog => [String(dialog.props.title), String(dialog.props.description)]),
    dismiss: () => act(() => ui.dialog().onConfirm()),
  };
}

for (const view of ["list", "icons", "columns"]) {
  test(`${view}: Open hands one file to Kit from the keyboard, the menus and its row`, async t => {
    const sent = host(t);
    const b = await browser(t, view);
    await b.select(picture.name);
    assert.equal(sent.length, 0, "a selection opens nothing");
    await b.keys("o");
    await b.keys("ArrowDown");
    await b.command();
    await b.menu("open", picture.name);
    assert.deepEqual(sent.map(request => request.paths), Array(4).fill([path(picture.name)]));
    assert.equal(new Set(sent.map(request => request.press.press)).size, 4, "each with the press that asked for it");
    assert.deepEqual(b.entries(picture.name), ["open", "openWith"]);
    assert.deepEqual(b.message(), [], "nothing is said when it was taken");
    assert.deepEqual(b.browser.get().selected, [picture.name]);
    assert.equal(b.browser.get().path, "");
    assert.deepEqual(b.pane().selected, [picture.name]);
  });

  test(`${view}: the menu of a row that is not selected opens that row`, async t => {
    const sent = host(t);
    const b = await browser(t, view);
    await b.select(picture.name);
    await b.menu("open", other.name);
    assert.deepEqual(sent.map(request => request.paths), [[path(other.name)]]);
    assert.deepEqual(b.browser.get().selected, [other.name]);
  });

  test(`${view}: a folder is still visited and a link is handed to nobody`, async t => {
    const sent = host(t);
    const b = await browser(t, view);
    await b.select(link.name);
    await b.command();
    await b.menu("open", link.name);
    assert.ok(!b.entries(link.name).includes("open"));
    await b.select(folder.name);
    await b.command();
    assert.equal(b.browser.get().path, folder.name);
    assert.equal(sent.length, 0);
  });

  test(`${view}: several files go in one call, and not with a folder among them`, async t => {
    const sent = host(t);
    const b = await browser(t, view);
    await b.select(picture.name, other.name);
    assert.ok(b.entries(picture.name, other.name).includes("open"));
    await b.command();
    assert.deepEqual(sent.map(request => request.paths), [[path(picture.name), path(other.name)]]);
    await b.select(picture.name, folder.name);
    assert.ok(!b.entries(picture.name, folder.name).includes("open"));
    await b.command();
    await b.menu("open", picture.name, folder.name);
    assert.equal(sent.length, 1);
    assert.equal(b.browser.get().path, "");
  });

  test(`${view}: a disk that was put in offers no Open for its files`, async t => {
    const sent = host(t);
    const b = await browser(t, view, { home: null });
    await b.select(picture.name);
    await b.command();
    await b.menu("open", picture.name);
    assert.ok(!b.entries(picture.name).includes("open"));
    await b.select(picture.name, other.name);
    await b.command();
    assert.equal(sent.length, 0);
    await b.select(folder.name);
    await b.command();
    assert.equal(b.browser.get().path, folder.name);
  });
}

for (const view of ["list", "icons", "columns"]) {
  test(`${view}: a double press opens the file, and two while it is on its way open it once`, async t => {
    const first = Promise.withResolvers();
    const sent = host(t, () => first.promise);
    const b = await browser(t, view);
    await b.doublePress(picture.name);
    await b.doublePress(picture.name);
    await b.command();
    assert.deepEqual(sent.map(request => request.paths), [[path(picture.name)]]);
    assert.deepEqual(b.message(), []);
    await act(async () => { first.resolve(delivered); });
    assert.deepEqual(b.message(), []);
    await b.doublePress(picture.name);
    assert.equal(sent.length, 2, "asked again later, it is sent again");
  });

  test(`${view}: a name that is not text goes as its bytes`, async t => {
    const sent = host(t, () => ({ kind: "fileMissing" }));
    const b = await browser(t, view);
    await b.doublePress(bytes.name);
    assert.deepEqual(sent[0].paths, [Buffer.concat([Buffer.from(HOME + "/"), Buffer.of(255), Buffer.from(".jpg")])]);
    assert.deepEqual(b.message(), [["Couldn’t Open", "“\\xFF.jpg” is no longer there."]]);
  });
}

test("File has Open, before its way to the Trash", () => {
  const items = BROWSER_MENUS[0].items;
  assert.ok(items.some(entry => entry.command === Open || entry === Open || entry.command?.id === Open.id));
});

const choice = reason => ({ kind: "needsChoice", reason, fileKind: "image/jpeg", apps: [viewer] });
const said = (text, title = "Couldn’t Open") => [title, text];
const MESSAGES = [
  [{ kind: "noApp", fileKind: "image/jpeg", reason: "noDefault" }, said("No installed app can open “Lake.jpg”.")],
  ...["application/x-executable", "application/vnd.appimage", "application/x-iso9660-appimage"].map(fileKind => [
    { kind: "noApp", fileKind, reason: "noDefault" },
    said("“Lake.jpg” is a program, and Rouge doesn’t start programs from files.", "Program Not Started"),
  ]),
  [{ kind: "noAnswer", app: viewer }, said("Preview didn’t answer. “Lake.jpg” may still open.", "No Answer")],
  [{ kind: "startFailed", app: viewer }, said("Preview couldn’t be started to open “Lake.jpg”.")],
  [{ kind: "kindNotOpened", app: viewer, fileKind: "image/jpeg" }, said("Preview can’t open “Lake.jpg”.")],
  [{ kind: "nameNotCarried", app: viewer }, said("Preview can’t open a file with a name like “Lake.jpg”.")],
  [{ kind: "refused", reason: "notInHome", app: viewer }, said("Preview can only open files in your Files folder.")],
  [{ kind: "refused", reason: "byApp", app: viewer }, said("Preview didn’t accept “Lake.jpg”.")],
  [{ kind: "refused", reason: "temporaryFolder" }, said("Copy “Lake.jpg” out of the temporary folder before opening it.")],
  [{ kind: "fileMissing" }, said("“Lake.jpg” is no longer there.")],
  [{ kind: "fileUnreadable", errno: 13 }, said("You don’t have permission to open “Lake.jpg”.")],
  [{ kind: "fileUnreadable", isTimedOut: true }, said("The disk with “Lake.jpg” didn’t answer.")],
  [{ kind: "fileUnreadable" }, said("Files couldn’t read “Lake.jpg”.")],
  [{ kind: "closedBeforeDelivery" }, said("The disk was closed before “Lake.jpg” could be opened.")],
  [new Error("no module"), said("Files couldn’t open “Lake.jpg”.")],
];

test("each answer that is not a handover is told in one sentence, and can be asked again", async t => {
  let answer;
  const sent = host(t, () => { if (answer instanceof Error) throw answer; return answer; });
  const b = await browser(t);
  for (const [reply, message] of MESSAGES) {
    answer = reply;
    const before = sent.length;
    await b.doublePress(picture.name);
    assert.deepEqual(b.message(), [message]);
    await b.dismiss();
    assert.deepEqual(b.message(), []);
    assert.equal(sent.length, before + 1, "told once, sent once");
    assert.deepEqual(b.browser.get().selected, [picture.name]);
  }
  assert.ok(sent.every(request => request.appId === undefined), "no app is picked for the person");
});

test("given up or taken, nothing is said", async t => {
  let answer;
  host(t, () => answer);
  const b = await browser(t);
  for (answer of [delivered, { kind: "canceled" }]) {
    await b.doublePress(picture.name);
    assert.deepEqual(b.message(), []);
  }
});

test("the message stays when the listing loses the file, and when the answer comes after another selection", async t => {
  let reply = Promise.withResolvers();
  host(t, () => reply.promise);
  const b = await browser(t);
  await b.doublePress(picture.name);
  await b.replace([folder, other]);
  await act(async () => { reply.resolve({ kind: "fileMissing" }); });
  assert.deepEqual(b.message(), [["Couldn’t Open", "“Lake.jpg” is no longer there."]]);
  // Nor does a listing that changes while it is read take it down.
  await b.replace([other]);
  await b.replace([folder]);
  assert.deepEqual(b.message(), [["Couldn’t Open", "“Lake.jpg” is no longer there."]]);
  await b.dismiss();
  await b.replace(ROWS);
  reply = Promise.withResolvers();
  await b.doublePress(picture.name);
  await b.select(other.name);
  await act(async () => { reply.resolve({ kind: "noAnswer", app: viewer }); });
  assert.deepEqual(b.message(), [["No Answer", "Preview didn’t answer. “Lake.jpg” may still open."]]);
});

test("a file replaced under the same name between the listing and the press is opened as it now is", async t => {
  const sent = host(t);
  const b = await browser(t);
  await b.replace([{ ...picture }, folder]);
  await b.doublePress(picture.name);
  assert.deepEqual(sent.map(request => request.paths), [[path(picture.name)]]);
});

test("several files say one sentence for what did not open", async t => {
  let answers;
  host(t, () => answers);
  const b = await browser(t);
  const open = async next => {
    answers = next;
    await b.select(folder.name);
    await b.select(picture.name, other.name);
    await b.command();
    const message = b.message();
    if (message.length) await b.dismiss();
    return message;
  };
  assert.deepEqual(await open([delivered, delivered]), []);
  assert.deepEqual(await open([delivered, { kind: "fileMissing" }]),
    [["Couldn’t Open", `“${other.name}” is no longer there.`]]);
  assert.deepEqual(await open([{ kind: "fileMissing" }, { kind: "fileMissing" }]),
    [["Couldn’t Open", "2 of the 2 files couldn’t be opened."]]);
  assert.deepEqual(await open([{ kind: "noAnswer", app: viewer }, { kind: "fileMissing" }]),
    [["Couldn’t Open", "An app didn’t answer. Some of the 2 files may not have opened."]]);
});

const answered = (opened, kept) => ({ kind: "answered", appId: viewer.id, opened, kept });

test("with no app used without asking, Open With is asked about that file, and Cancel changes nothing", async t => {
  for (const reason of ["noDefault", "savedAppUnavailable", "choicesUnreadable"]) {
    await t.test(reason, async t => {
      const sent = host(t, () => choice(reason));
      const b = await browser(t);
      assert.equal(b.asking(), undefined);
      await b.doublePress(picture.name);
      assert.deepEqual(b.asking().paths, [path(picture.name)]);
      assert.deepEqual(b.message(), []);
      await act(() => b.asking().onDone({ kind: "canceled" }));
      assert.equal(b.asking(), undefined);
      assert.deepEqual(b.message(), []);
      assert.deepEqual(b.browser.get().selected, [picture.name]);
      await b.doublePress(picture.name);
      assert.ok(b.asking(), "asked again the next time");
      assert.equal(sent.length, 2);
      assert.ok(sent.every(request => request.appId === undefined), "Files picks no app");
    });
  }
});

const OUTCOMES = [
  ["taken", answered([delivered]), []],
  ["taken and kept", answered([delivered], { kind: "saved", didOthersChange: false }), []],
  ["taken, not kept", answered([delivered], { kind: "failed", didOthersChange: false }),
    [["Default Not Saved", "Files couldn’t confirm that your choice of default app was saved."]]],
  ["taken, not known to be kept", answered([delivered], { kind: "unknown" }),
    [["Default Not Saved", "Files couldn’t confirm that your choice of default app was saved."]]],
  ["kept, with other defaults changed", answered([delivered], { kind: "saved", didOthersChange: true }), []],
  ["not taken, whatever was kept", answered([{ kind: "startFailed", app: viewer }], { kind: "unknown" }),
    [["Couldn’t Open", "Preview couldn’t be started to open “Lake.jpg”."]]],
  ["no app", { kind: "noApp", fileKind: "image/jpeg" }, [["Couldn’t Open", "No installed app can open “Lake.jpg”."]]],
  ["gone", { kind: "unopenable", result: { kind: "fileMissing" } }, [["Couldn’t Open", "“Lake.jpg” is no longer there."]]],
  ["kinds", { kind: "severalKinds" },
    [["Couldn’t Open", "No default app is chosen for these files, and they are of different kinds."]]],
];

test("what Open With came to is told, opening and keeping apart", async t => {
  for (const [name, outcome, message] of OUTCOMES) {
    await t.test(name, async t => {
      host(t, () => choice("noDefault"));
      const b = await browser(t);
      await b.doublePress(picture.name);
      const { onChosen, onDone } = b.asking();
      if (outcome.kind === "answered") {
        await act(() => onChosen(viewer.id));
        assert.equal(String(b.ui.toolbar().subtitle), "Opening…");
      }
      await act(() => (b.asking()?.onDone ?? onDone)(outcome));
      assert.equal(b.asking(), undefined);
      assert.notEqual(String(b.ui.toolbar().subtitle), "Opening…");
      assert.deepEqual(b.message(), message);
    });
  }
});

test("a chosen Open With stays when a change to a name begins, and is not asked again", async t => {
  host(t, () => choice("noDefault"));
  const b = await browser(t, "list", { edits: {} });
  await b.doublePress(picture.name);
  await act(() => b.asking().onChosen(viewer.id));
  const asking = b.ui.all(OpenWithFiles)[0];
  await b.ui.rename();
  assert.ok(b.message().length || b.ui.hasHost("files-table-edit"), "a name is edited, or why it cannot be is said");
  assert.equal(b.ui.all(OpenWithFiles)[0], asking);
});

test("of several files, Open With is asked about those that need it, once", async t => {
  host(t, () => [delivered, choice("noDefault")]);
  const b = await browser(t);
  await b.select(picture.name, other.name);
  await b.command();
  assert.deepEqual(b.asking().paths, [path(other.name)]);
  assert.deepEqual(b.message(), []);
});

// Columns, as Kit calls them: a press on a row that is not chosen is its selection, the second of a
// double press is the row's onOpen alone, and assistive technology's Open is both in one turn. That a
// second press is counted, and only on its own row, is the renderer's: open.py checks it.
const within = [{ name: "Song.txt", kind: "file" }, { name: "Deeper", kind: "directory" }];
const inside = name => Buffer.from(`${HOME}/${folder.name}/${name}`);

function columns(b) {
  return {
    press: (index, key) => act(() => b.ui.column(index).onSelectionChange([key])),
    again: (index, key) => act(() => b.ui.column(index).onOpen([key])),
    open: (index, key) => act(() => { b.ui.column(index).onSelectionChange?.([key]); b.ui.column(index).onOpen([key]); }),
  };
}

const sentTo = sent => sent.map(request => request.paths);
const listAt = (b, index) => b.ui.all(List).find(node => node.props.testID === `files-columns-${index}`);

test("columns: a double press opens the file once, and gives the pressed row alone", async t => {
  const sent = host(t);
  const b = await browser(t, "columns");
  const c = columns(b);
  await b.select(picture.name, other.name);
  await c.press(0, other.name);
  await c.again(0, other.name);
  assert.deepEqual(sentTo(sent), [[path(other.name)]]);
  assert.deepEqual(b.browser.get().selected, [other.name]);
});

test("columns: a double press on a folder moves into it, and does nothing twice", async t => {
  const sent = host(t);
  const b = await browser(t, "columns", { within });
  const c = columns(b);
  await c.press(0, folder.name);
  assert.equal(b.browser.get().path, "", "one press shows its pane and stays");
  const before = b.ui.focusedPanes().length;
  await c.again(0, folder.name);
  assert.equal(b.browser.get().path, folder.name);
  assert.deepEqual(b.ui.focusedPanes().slice(before), ["files-columns-1-pane"], "the keyboard is in its pane");
  assert.equal(sent.length, 0);
});

test("columns: only a folder and a file that can be handed over are offered Open", async t => {
  host(t);
  const b = await browser(t, "columns", { within });
  const offered = (ui, index, name) => ui.column(index).isOpenable({ id: name });
  assert.deepEqual([picture, folder, link].map(row => offered(b.ui, 0, row.name)), [true, true, false]);
  await b.select(folder.name);
  assert.equal(offered(b.ui, 1, within[0].name), true, "in the column of the folder shown");
  const disk = await browser(t, "columns", { home: null, within });
  assert.deepEqual([picture, folder].map(row => offered(disk.ui, 0, row.name)), [false, true]);
  await disk.select(folder.name);
  assert.equal(offered(disk.ui, 1, within[0].name), false);
});

test("columns: a column keeps its list as the window comes to its folder and leaves it", async t => {
  host(t);
  const b = await browser(t, "columns", { within });
  const c = columns(b);
  await c.press(0, folder.name);
  const shown = listAt(b, 1), parent = listAt(b, 0);
  const contentKey = shown.props.contentKey;
  await c.press(1, within[0].name);
  assert.equal(b.browser.get().path, folder.name);
  assert.equal(listAt(b, 1), shown, "the list that was pressed is the folder's own");
  assert.equal(listAt(b, 0), parent);
  assert.equal(shown.props.contentKey, contentKey, "and is not asked to scroll anew");
  assert.equal(shown.props.shouldAutoFocus, true);
  await c.press(0, picture.name);
  assert.equal(listAt(b, 0), parent);
});

test("columns: a column that is not the window's opens from its own folder", async t => {
  await t.test("the folder shown to the right, by a double press", async t => {
    const sent = host(t);
    const b = await browser(t, "columns", { within });
    const c = columns(b);
    await c.press(0, folder.name);
    await c.press(1, within[0].name);
    await c.again(1, within[0].name);
    assert.deepEqual(sentTo(sent), [[inside(within[0].name)]]);
  });
  await t.test("to the left, by a double press", async t => {
    const sent = host(t);
    const b = await browser(t, "columns", { within });
    const c = columns(b);
    await b.select(folder.name);
    await b.command();
    await c.press(0, picture.name);
    await c.again(0, picture.name);
    assert.deepEqual(sentTo(sent), [[path(picture.name)]]);
    assert.equal(b.browser.get().path, "");
  });
  await t.test("a file, by assistive technology, in one turn", async t => {
    const sent = host(t);
    const b = await browser(t, "columns", { within });
    const c = columns(b);
    await c.press(0, folder.name);
    await c.open(1, within[0].name);
    assert.deepEqual(sentTo(sent), [[inside(within[0].name)]]);
    assert.equal(b.browser.get().path, folder.name);
  });
  await t.test("a folder, by assistive technology, in one turn", async t => {
    host(t);
    const b = await browser(t, "columns", { within });
    const c = columns(b);
    await c.press(0, folder.name);
    await c.open(1, within[1].name);
    assert.equal(b.browser.get().path, `${folder.name}/${within[1].name}`);
  });
});

test("columns: the strip is no narrower until the next navigation", async t => {
  host(t);
  const b = await browser(t, "columns", { within });
  const c = columns(b);
  const trail = () => b.ui.host("files-columns-trail").style?.w;
  await c.press(0, folder.name);
  await b.command();
  await c.press(1, within[0].name);
  assert.equal(trail(), undefined);
  await c.press(0, picture.name);
  assert.equal(trail(), 3 * 235, "the room of the panes that went");
  await c.press(0, folder.name);
  assert.equal(trail(), 3 * 235, "a selection is no navigation");
  await b.command();
  assert.equal(trail(), undefined);
  await c.press(1, within[0].name);
  await act(() => b.ui.host("files-columns-1-pane").onKeyDown({ key: "ArrowLeft" }));
  assert.equal(b.browser.get().path, "");
  assert.equal(trail(), undefined, "an arrow keeps no room: its column must come into view");
});

// Open With… (T3243): the command, and the desktop's real dialog and flow over a stand-in service.
const editor = Object.freeze({ id: "sample.edit", name: "Paint" });
const pictures = [picture, { name: "Hill.jpeg", kind: "file" }];

function service(t, { defaultFrom = "person" } = {}) {
  const opened = [], saved = [];
  let defaultId = viewer.id;
  const calls = {
    appsForFiles: async paths => {
      const apps = [viewer, editor];
      return { kind: "files", common: apps, files: paths.map(() => ({
        kind: "apps", fileKind: "image/jpeg", apps, defaultId, defaultFrom,
      })) };
    },
    appsForKind: async () => ({ kind: "apps", name: "JPEG image", apps: [] }),
    openFilesWith: async (paths, appId) => {
      opened.push({ paths, appId });
      return paths.map(() => ({ kind: "delivered", app: viewer }));
    },
    saveDefaultApp: async (fileKind, appId) => {
      saved.push([fileKind, appId]);
      defaultId = appId;
      return { kind: "saved", didOthersChange: false };
    },
  };
  const fakes = [fake(useOpenWithFiles, function useStandIn(paths, onChosen, onDone) {
    const [question, setQuestion] = useState();
    useEffect(() => { void readQuestion(paths, calls).then(read => (read.kind === "ask" ? setQuestion(read) : onDone(read))); }, []);
    return {
      asked: question?.asked,
      open: (appId, isAlways) => {
        setQuestion(undefined);
        void openChosen(paths, question.fileKind, appId, isAlways, calls, onChosen, onDone);
      },
      cancel: () => { setQuestion(undefined); onDone({ kind: "canceled" }); },
    };
  })];
  return { opened, saved, fakes };
}

const askingDialog = b => b.ui.dialogs().find(dialog => dialog.props.testID === "open-with")?.props;
const appList = b => b.ui.all(List).find(node => node.props.testID === "open-with-apps").props;
const marks = b => appList(b).sections.flatMap(section => section.items).map(item => [item.id, item.accessory]);
const isOffered = b => b.ui.registry.stateOf(OpenWith).isEnabled;
const chooseFrom = (b, action, ...keys) => act(() => b.ui.menu().onAction(action, keys));

test("File has Open With… right below Open", () => {
  const items = BROWSER_MENUS[0].items;
  const at = items.findIndex(entry => entry.command?.id === Open.id || entry.id === Open.id);
  assert.equal((items[at + 1].command ?? items[at + 1]).id, OpenWith.id);
});

for (const view of ["list", "icons", "columns"]) {
  test(`${view}: Open With… is offered for files of one kind, and for nothing else`, async t => {
    host(t);
    const rows = [folder, ...pictures, bytes, link, other];
    const b = await browser(t, view, { rows, fakes: service(t).fakes });
    const names = list => b.entries(...list);
    for (const chosen of [[picture.name], [picture.name, pictures[1].name, bytes.name]]) {
      await b.select(...chosen);
      assert.equal(isOffered(b), true, chosen);
      const entries = names(chosen);
      assert.equal(entries[entries.indexOf("open") + 1], "openWith");
    }
    for (const chosen of [[folder.name], [link.name], [picture.name, other.name], [picture.name, folder.name]]) {
      await b.select(...chosen);
      assert.equal(isOffered(b), false, chosen);
      assert.ok(!names(chosen).includes("openWith"), chosen);
      await chooseFrom(b, "openWith", ...chosen);
      assert.equal(askingDialog(b), undefined);
    }
    await b.select();
    assert.equal(isOffered(b), false);
  });

  test(`${view}: a disk that was put in offers no Open With…`, async t => {
    host(t);
    const b = await browser(t, view, { home: null });
    await b.select(picture.name);
    assert.equal(isOffered(b), false);
    assert.ok(!b.entries(picture.name).includes("openWith"));
  });

  test(`${view}: Open With… shows the present default; Open Once keeps it, Always Open changes it`, async t => {
    const sent = host(t);
    const stand = service(t);
    const b = await browser(t, view, { fakes: stand.fakes });
    await b.select(folder.name);
    // A right click on a file that is not selected acts on that file.
    await chooseFrom(b, "openWith", picture.name);
    assert.deepEqual(b.browser.get().selected, [picture.name]);
    assert.equal(sent.length, 0, "no app is started to ask");
    assert.deepEqual(appList(b).selected, [viewer.id], "the default comes chosen");
    assert.deepEqual(marks(b), [[viewer.id, "Your default"], [editor.id, ""]]);
    assert.equal(askingDialog(b).alternate.isDisabled, true, "it is the default already");
    await act(() => askingDialog(b).onCancel());
    assert.equal(askingDialog(b), undefined);
    assert.deepEqual([stand.opened, stand.saved], [[], []], "Escape does nothing");
    assert.deepEqual(b.browser.get().selected, [picture.name]);

    await act(() => { b.ui.registry.invoke(OpenWith); });
    await act(() => appList(b).onSelectionChange([editor.id]));
    await act(() => askingDialog(b).onConfirm());
    assert.deepEqual(stand.opened, [{ paths: [path(picture.name)], appId: editor.id }]);
    assert.deepEqual(stand.saved, [], "Open Once leaves the default");

    await chooseFrom(b, "openWith", picture.name);
    assert.deepEqual(appList(b).selected, [viewer.id]);
    await act(() => appList(b).onSelectionChange([editor.id]));
    await act(() => askingDialog(b).alternate.onPress());
    assert.deepEqual(stand.saved, [["image/jpeg", editor.id]]);
    assert.equal(stand.opened.length, 2);

    await chooseFrom(b, "openWith", picture.name);
    assert.deepEqual(marks(b), [[viewer.id, ""], [editor.id, "Your default"]]);
    assert.deepEqual(b.message().filter(([title]) => title !== "Open With"), []);
  });
}

test("a default of the system is marked as used now, and several files go together", async t => {
  host(t);
  const stand = service(t, { defaultFrom: "system" });
  const b = await browser(t, "list", { rows: [...pictures, other], fakes: stand.fakes });
  await b.select(picture.name, pictures[1].name);
  await act(() => { b.ui.registry.invoke(OpenWith); });
  assert.deepEqual(marks(b), [[viewer.id, "Used now"], [editor.id, ""]]);
  await act(() => askingDialog(b).onConfirm());
  assert.deepEqual(stand.opened, [{ paths: [path(picture.name), path(pictures[1].name)], appId: viewer.id }]);
});

test("files that turn out to be of different kinds are said to be, for Open With…", async t => {
  host(t);
  const b = await browser(t);
  await b.select(picture.name);
  await act(() => { b.ui.registry.invoke(OpenWith); });
  await act(() => b.asking().onDone({ kind: "severalKinds" }));
  assert.deepEqual(b.message(), [["Couldn’t Open", "These files are of different kinds. Choose files of one kind to use Open With…"]]);
});
