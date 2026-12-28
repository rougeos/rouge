import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-edits-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "edits.mjs");
await build({
  stdin: {
    contents: `export { Actions } from "./src/files.canvas.tsx";
      export { Files } from "./src/files.tsx";
      export { FilesWindowContext } from "./src/useWindowState.ts";
      export { FolderCacheContext } from "./src/useFolder.ts";
      export { FilesWindows } from "./src/windowState.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesToolbar } from "./src/filesToolbar.tsx";
      export { CommandWindow } from "@rouge-kit/commands";
      export { native } from "@rouge-kit/react";
      export { Dialog, Table } from "@rouge-kit/components";`,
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
  Actions, Files, FilesWindowContext, FilesWindows, FolderCacheContext, LiveDb,
  FilesToolbar, CommandWindow, Dialog, Table, native,
} = await import(pathToFileURL(bundle).href);

async function preview(t, screen = Actions.render()) {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  t.mock.method(native, "publishCommands", () => {});
  const focus = t.mock.method(native, "focus", () => {});
  const focusFirst = t.mock.method(native, "focusFirst", async () => true);
  let tree;
  t.after(async () => {
    await act(() => tree?.unmount());
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  await act(() => {
    tree = create(screen, {
      createNodeMock: node => ["files-table-edit", "files-table-pane"].includes(node.props.testID)
        ? { id: node.props.testID } : null,
    });
  });
  const { registry } = tree.root.findByType(CommandWindow).props;
  const key = async (key, mod = false) => {
    let ran;
    await act(() => {
      ran = registry.key({ key, cmd: mod, ctrl: mod && registry.platform === "other", alt: false, shift: mod });
    });
    return ran;
  };
  const host = testID => tree.root.find(node => typeof node.type === "string" && node.props.testID === testID).props;
  const field = () => host("files-table-edit");
  const table = () => tree.root.findByType(Table).props;
  return {
    table, field, host, focus, registry,
    focusedPanes: () => focusFirst.mock.calls.map(call => call.arguments[0].id),
    dialog: () => tree.root.findByType(Dialog).props,
    toolbar: () => tree.root.findByType(FilesToolbar).props,
    select: (...keys) => act(() => table().onSelectionChange(keys)),
    rename: () => key("Enter"),
    createFolder: () => key("n", true),
    type: text => act(() => field().onChangeText(text)),
    submit: () => act(() => field().onSubmit(table().edit.text)),
    escape: () => act(() => field().onKeyDown({ key: "Escape" })),
  };
}

test("File and Mod+N open one window per press and respect the browser’s edits", async t => {
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  browser.update({ selected: ["Dawn.jpg"] });
  const listing = { entries: [{ name: "Dawn.jpg", kind: "file" }] };
  const cache = {
    get: () => listing,
    subscribe: () => () => {},
    edits: { prepareCreateFolder: async () => assert.fail, prepareRename: async () => assert.fail },
  };
  const onNewWindow = t.mock.fn();
  const ui = await preview(t, createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: browser },
      createElement(Files, { isAppWindow: true, testID: "files", onNewWindow }))));
  t.after(() => {
    browser.finish("ended");
    db.raw.close();
  });
  const { registry } = ui;
  const entry = () => registry.snapshot().menus.find(menu => menu.title === "File").items
    .find(item => item.id === "file.newWindow");
  const choose = () => registry.invokeMenuItem(registry.menus[0].items, entry().value);
  const key = { key: "n", cmd: true, ctrl: registry.platform === "other", alt: false, shift: false };
  assert.equal(entry().title, "New Window");
  assert.equal(entry().shortcut, "Mod+N");
  assert.equal(entry().isEnabled, true);
  assert.equal(choose(), true);
  await act(() => registry.setField({ can: ["selectAll"], edit: assert.fail }));
  assert.equal(registry.key(key), true);
  assert.equal(registry.key({ ...key, repeat: true }), false);
  assert.equal(onNewWindow.mock.callCount(), 2);
  await act(() => registry.setField(undefined));

  assert.equal(await ui.createFolder(), true);
  assert.equal(String(ui.dialog().title), "New Folder");
  assert.equal(entry().isEnabled, false);
  assert.equal(choose(), false);
  assert.equal(registry.key(key), false);
  await act(() => ui.dialog().onCancel());
  assert.equal(entry().isEnabled, true);
  await ui.rename();
  await ui.type("Dawn.png");
  assert.equal(registry.key(key), false);
  await ui.submit();
  assert.equal(choose(), false);
  assert.equal(registry.key(key), false);
  await act(() => ui.dialog().onCancel());
  await ui.escape();
  assert.equal(registry.key(key), true);
  assert.equal(onNewWindow.mock.callCount(), 3);
  assert.deepEqual(ui.table().selected, ["Dawn.jpg"]);
  assert.deepEqual(registry.snapshot().errors, []);
});

test("Return edits the displayed name and Cancel restores the draft and selected ending", async t => {
  const ui = await preview(t);
  assert.equal(await ui.rename(), true);
  assert.equal(ui.field().defaultValue, "Lake at dusk");
  assert.deepEqual(ui.field().initialSelection, { start: 0, end: 12 });
  assert.equal(await ui.rename(), false);
  assert.equal(await ui.createFolder(), false);
  await ui.type("River.PNG");
  await ui.submit();
  assert.equal(ui.table().edit, undefined);
  assert.equal(String(ui.dialog().confirmLabel), "Use “.PNG”");
  assert.equal(String(ui.dialog().alternate.label), "Keep “.PNG.jpg”");
  assert.match(String(ui.dialog().description), /“Lake at dusk.jpg” to “River.PNG” or “River.PNG.jpg”/);
  await act(() => ui.dialog().onCancel());
  assert.equal(ui.focus.mock.callCount(), 2);
  assert.deepEqual(ui.focusedPanes(), []);
  assert.equal(ui.field().defaultValue, "River.PNG");
  assert.deepEqual(ui.field().initialSelection, { start: 6, end: 9 });
  await ui.submit();
  await act(() => ui.dialog().onConfirm());
  assert.deepEqual(ui.table().selected, ["River.PNG"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
  assert.equal(ui.table().rows.find(row => row.name === "River.PNG").label, "River");
});

test("visible Map.jpg keeps the same two choices even when blur and a row press coincide", async t => {
  const ui = await preview(t);
  await ui.select("Map.jpg");
  assert.equal(await ui.rename(), true);
  assert.equal(ui.field().defaultValue, "Map.jpg");
  assert.deepEqual(ui.field().initialSelection, { start: 0, end: 3 });
  await ui.type("Map.png.jpg");
  await act(() => {
    ui.field().onBlur();
    ui.table().onSelectionChange(["Projects"]);
    ui.table().onOpen(["Projects"]);
  });
  assert.equal(String(ui.dialog().confirmLabel), "Use “.png”");
  assert.equal(String(ui.dialog().alternate.label), "Keep “.png.jpg”");
  assert.deepEqual(ui.table().selected, ["Map.jpg"]);
  await act(() => ui.dialog().onCancel());
  assert.equal(ui.field().defaultValue, "Map.png.jpg");
  assert.deepEqual(ui.field().initialSelection, { start: 4, end: 7 });
  await ui.submit();
  await act(() => ui.dialog().alternate.onPress());
  assert.deepEqual(ui.table().selected, ["Map.png.jpg"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
  await ui.rename();
  assert.equal(ui.field().defaultValue, "Map.png.jpg");
  await ui.submit();
  assert.equal(ui.table().edit, undefined);
  assert.deepEqual(ui.table().selected, ["Map.png.jpg"]);
});

test("a filtered-out name still blocks just the conflicting extension choice", async t => {
  const ui = await preview(t);
  await act(() => ui.toolbar().onSearch("Lake"));
  await ui.select("Lake at dusk.jpg");
  await ui.rename();
  await ui.type("Map.pdf.jpg");
  await ui.submit();
  assert.equal(ui.dialog().isConfirmDisabled, true);
  assert.equal(ui.dialog().alternate.isDisabled, false);
  await act(() => ui.dialog().alternate.onPress());
  assert.equal(ui.toolbar().search, "");
  assert.deepEqual(ui.table().selected, ["Map.pdf.jpg"]);
  assert.ok(ui.table().rows.some(row => row.name === "Map.pdf"));
});

test("ordinary stem edits stay quiet and invalid drafts keep the field and its reason", async t => {
  const ui = await preview(t);
  await ui.rename();
  await ui.type("Map");
  await ui.submit();
  assert.equal(String(ui.table().edit.error), "An item with this name already exists.");
  assert.equal(ui.host("files-table-edit-error").overlay.anchor, "files-table-edit");
  await ui.type("Sun/rise");
  assert.equal(ui.table().edit.error, undefined);
  await ui.submit();
  assert.match(String(ui.table().edit.error), /slash/);
  await ui.escape();
  assert.equal(ui.table().edit, undefined);
  assert.deepEqual(ui.table().selected, ["Lake at dusk.jpg"]);
  await act(() => ui.toolbar().actions.onRename());
  await ui.type("Sun.rise");
  await ui.submit();
  assert.deepEqual(ui.table().selected, ["Sun.rise.jpg"]);
  assert.deepEqual(ui.focusedPanes(), []);
});

test("direct extension removal warns and restores a collapsed caret on Cancel", async t => {
  const ui = await preview(t);
  await ui.select("Map.jpg");
  await ui.rename();
  await ui.type("Map");
  await ui.submit();
  assert.equal(String(ui.dialog().confirmLabel), "Remove Extension");
  assert.equal(ui.dialog().alternate, undefined);
  await act(() => ui.dialog().onCancel());
  assert.deepEqual(ui.field().initialSelection, { start: 3, end: 3 });
  await ui.type("Map.jpg");
  await ui.submit();
  assert.deepEqual(ui.table().selected, ["Map.jpg"]);
});

test("New Folder validates names, supports cancel and creates a selected folder", async t => {
  const ui = await preview(t);
  await ui.select("Map.jpg", "Map.pdf");
  assert.equal(await ui.rename(), false);
  assert.equal(await ui.createFolder(), true);
  assert.equal(ui.dialog().isConfirmDisabled, true);
  const field = () => ui.host("files-name-field");
  await act(() => field().onChangeText("Projects"));
  assert.equal(ui.dialog().isConfirmDisabled, true);
  assert.equal(field()["aria-invalid"], true);
  await act(() => ui.dialog().onCancel());
  assert.deepEqual(ui.table().selected, ["Map.jpg", "Map.pdf"]);
  assert.deepEqual(ui.focusedPanes(), []);
  await act(() => ui.toolbar().actions.onNewFolder());
  await act(() => field().onChangeText("Flowers.jp"));
  assert.equal(ui.dialog().isConfirmDisabled, false);
  await act(() => {
    field().onChangeText("Flowers.jpg");
    field().onSubmit("Flowers.jpg");
  });
  assert.deepEqual(ui.table().selected, ["Flowers.jpg"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
  assert.equal(ui.table().rows.find(row => row.name === "Flowers.jpg").kind, "directory");
  await ui.rename();
  assert.deepEqual(ui.field().initialSelection, { start: 0, end: 11 });
  await ui.type("Flowers.png");
  await ui.submit();
  assert.deepEqual(ui.table().selected, ["Flowers.png"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
});

test("a late conflict restores the draft, a completed write with no verification only offers dismissal", async t => {
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  browser.update({ selected: ["Dawn.jpg"] });
  const listing = { entries: [{ name: "Dawn.jpg", kind: "file" }] };
  const pending = Promise.withResolvers();
  const apply = t.mock.fn(async name => name === "Noon.jpg" ? pending.promise : "unverified");
  const cache = {
    get: () => listing,
    subscribe: () => () => {},
    edits: { prepareRename: t.mock.fn(async () => apply) },
  };
  const ui = await preview(t, createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files" }))));
  t.after(() => {
    browser.finish("ended");
    db.raw.close();
  });
  await ui.rename();
  await ui.type("Noon");
  await ui.submit();
  assert.equal(await ui.rename(), false);
  assert.equal(await ui.createFolder(), false);
  await act(() => pending.reject(Object.assign(new Error(), { code: "EEXIST" })));
  assert.equal(ui.field().defaultValue, "Noon");
  assert.equal(ui.focus.mock.callCount(), 2);
  assert.deepEqual(ui.field().initialSelection, { start: 0, end: 4 });
  assert.equal(String(ui.table().edit.error), "An item with this name already exists.");
  await ui.submit();
  assert.equal(apply.mock.callCount(), 1);
  await ui.type("Afternoon");
  await ui.submit();
  assert.equal(cache.edits.prepareRename.mock.callCount(), 1);
  assert.equal(ui.table().edit, undefined);
  assert.match(String(ui.dialog().description), /couldn’t verify/);
  assert.equal(ui.dialog().alternate, undefined);
  assert.equal(ui.dialog().onCancel, undefined);
  await act(() => ui.dialog().onConfirm());
  assert.equal(ui.toolbar().actions.canRename, true);
  assert.deepEqual(apply.mock.calls.map(call => call.arguments[0]), ["Noon.jpg", "Afternoon.jpg"]);
});

test("a pending dialog focuses its completed selection once and leaves a later visit alone", async t => {
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  browser.update({ selected: ["Dawn.jpg"] });
  const rename = Promise.withResolvers();
  const create = Promise.withResolvers();
  let listing = { entries: [{ name: "Dawn.jpg", kind: "file" }] };
  const cache = {
    get: () => listing,
    subscribe: () => () => {},
    edits: {
      prepareRename: async () => () => rename.promise,
      prepareCreateFolder: async () => () => create.promise,
    },
  };
  const ui = await preview(t, createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files" }))));
  t.after(() => {
    browser.finish("ended");
    db.raw.close();
  });
  await ui.rename();
  await ui.type("Day.png");
  await ui.submit();
  await act(() => ui.dialog().onConfirm());
  assert.deepEqual(ui.focusedPanes(), []);
  await act(async () => {
    listing = { entries: [{ name: "Day.png", kind: "file" }] };
    rename.resolve("confirmed");
    await rename.promise;
  });
  assert.deepEqual(ui.table().selected, ["Day.png"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
  await ui.createFolder();
  await act(() => ui.host("files-name-field").onChangeText("Album"));
  await act(() => { ui.dialog().onConfirm(); });
  await act(() => {
    listing = { entries: [{ name: "Album", kind: "directory" }] };
    browser.update({ path: "Pictures", selected: ["Album"] });
  });
  await act(async () => {
    create.resolve("confirmed");
    await create.promise;
  });
  assert.deepEqual(ui.table().selected, ["Album"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
});
