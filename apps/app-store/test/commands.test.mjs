// Software's keys and menus (T3035): each with and without the search field in use, and off in the
// menu when it cannot run. The field is stood in for by what the core tells of one; window.py
// presses the real keys.
import assert from "node:assert/strict";
import { test } from "node:test";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { bundleControllers } from "./bundleControllers.mjs";

const { controllers } = await bundleControllers("commands", `
  export { AppStore } from "./src/appStore.tsx";
  export { AppTile } from "./src/appTile.tsx";
  export { Product } from "./src/product.tsx";
  export { useMarket } from "./src/useMarket.ts";
  export { CommandRegistry, CommandWindow } from "@rouge-kit/commands";
  export { Dialog, Sidebar } from "@rouge-kit/components";
  export { fake, Fakes, native } from "@rouge-kit/react";
`, [styleCompilerEsbuild()]);
const { AppStore, AppTile, Product, useMarket, CommandRegistry, CommandWindow, Sidebar, fake, Fakes, native } = controllers;
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const app = { id: "org.example.Editor", name: "Editor", category: 3, summary: "" };
// What a text field with the keyboard says it can do.
const FIELD = { can: ["copy", "paste", "selectAll"] };

async function open(t, market = {}, size = {}) {
  const fakes = [fake(useMarket, () => ({ apps: [app], state: { [app.id]: "installed" }, jobs: [], recent: [], ...market }))];
  const ran = [];
  let screen;
  // No window behind a test's renderer to publish the commands to.
  t.mock.method(native, "publishCommands", () => {});
  await act(() => {
    screen = create(createElement(Fakes, { fakes }, createElement(AppStore, {
      testID: "software", isAppWindow: true, defaultSection: "library", ...size,
      // Only the text fields are there to be given the keyboard: nothing else of a test's renderer is
      // a node of a window.
    })), { createNodeMock: element => element.type === "input" ? { testID: element.props.testID } : null });
  });
  t.after(() => act(() => screen.unmount()));
  const registry = screen.root.findByType(CommandWindow).props.registry;
  await act(() => registry.setWindowActions({ close: () => ran.push("close"), quit: () => ran.push("quit"), isQuitByClose: false }));
  // What Find asks of the search field. Whether its words are selected is what typing goes by.
  let isSelected = false;
  t.mock.method(native, "focus", node => ran.push(["focus", node.testID]));
  t.mock.method(native, "edit", (node, edit) => { isSelected = edit === "selectAll"; ran.push([edit, node.testID]); });
  const search = () => screen.root.find(node => node.type === "input" && node.props.testID === "software-search").props;
  const type = text => act(() => {
    search().onChangeText(isSelected ? text : search().value + text);
    isSelected = false;
  });
  const key = async (name, mods = {}) => {
    let took;
    await act(() => { took = registry.key({ key: name, shift: false, cmd: true, ctrl: registry.platform !== "mac", alt: false, repeat: false, ...mods }); });
    return took;
  };
  const menu = title => registry.resolveMenuBar().find(m => String(m.title) === title)?.items.filter(i => i.kind !== "separator") ?? [];
  const states = title => Object.fromEntries(menu(title).map(i => [String(i.title), i.isEnabled]));
  const field = isInUse => act(() => registry.setField(isInUse ? { can: FIELD.can, edit: edit => ran.push(["edit", edit]) } : undefined));
  const section = () => screen.root.findByType(Sidebar).props.selected;
  const openProduct = () => act(() => screen.root.findByType(AppTile).props.onPress());
  const isProduct = () => screen.root.findAllByType(Product).length === 1;
  return { screen, registry, ran, key, states, field, section, openProduct, isProduct, search, type };
}

test("the bar has Software's menus", async t => {
  const { registry } = await open(t);
  assert.deepEqual(registry.resolveMenuBar().map(m => [String(m.title), m.items.filter(i => i.kind !== "separator").map(i => `${i.title} ${i.shortcut ?? ""}`.trim())]), [
    ["Software", ["Quit Mod+Q"]],
    ["File", ["Close Window Mod+W"]],
    ["Edit", ["Undo Mod+Z", "Redo Shift+Mod+Z", "Cut Mod+X", "Copy Mod+C", "Paste Mod+V", "Select All Mod+A", "Find Mod+F"]],
    ["View", ["Reload Mod+R", "Hide Sidebar Alt+Mod+S"]],
    ["Go", ["Back Mod+["]],
  ]);
});

for (const isInUse of [false, true]) {
  const where = isInUse ? "with the search field in use" : "with the keyboard outside the search field";
  test(`Close Window, Quit, Find and Back run by their keys ${where}`, async t => {
    const { ran, key, field, openProduct, isProduct } = await open(t);
    await field(isInUse);
    assert.equal(await key("w"), true);
    assert.equal(await key("q"), true);
    assert.deepEqual(ran, ["close", "quit"]);
    assert.equal(await key("f"), true);
    assert.deepEqual(ran.slice(2), [["focus", "software-search"], ["selectAll", "software-search"]]);
    await openProduct();
    assert.equal(isProduct(), true);
    await field(isInUse);
    assert.equal(await key("["), true);
    assert.equal(isProduct(), false);
    // The Library was itself a step from Discover.
    assert.equal(await key("["), true);
    assert.equal(await key("["), false, "nothing to go back to");
  });
}

test("Alt-Left is Back too, where the shortcut key is Control", async t => {
  const { registry } = await open(t);
  assert.equal(registry.keymap.strokes("go.back", "other").length, 2);
  assert.equal(registry.keymap.strokes("go.back", "mac").length, 1);
});

test("a command that cannot run is off in the menu, and the field's edits are the field's", async t => {
  const { ran, key, states, field, openProduct, registry } = await open(t);
  assert.deepEqual(states("Edit"), { Undo: false, Redo: false, Cut: false, Copy: false, Paste: false, "Select All": false, Find: true });
  // Back to Discover, where the window begins: nothing is left to go back to.
  assert.deepEqual(states("Go"), { Back: true });
  await key("[");
  assert.deepEqual(states("Go"), { Back: false });
  await openProduct();
  assert.deepEqual(states("Go"), { Back: true });
  await field(true);
  assert.deepEqual(states("Edit"), { Undo: false, Redo: false, Cut: false, Copy: true, Paste: true, "Select All": true, Find: true });
  const edit = registry.menus.find(m => String(m.title) === "Edit").items;
  await act(() => registry.invokeMenuItem(edit, "edit.copy"));
  assert.deepEqual(ran, [["edit", "copy"]]);
});

test("Find selects the words already in the search field, and typing replaces them", async t => {
  const { key, search, type, field } = await open(t);
  await type("draw");
  assert.equal(search().value, "draw");
  // From the results, and again with the keyboard in the field.
  for (const [isInUse, words] of [[false, "sound"], [true, "clock"]]) {
    await field(isInUse);
    assert.equal(await key("f"), true);
    await type(words);
    assert.equal(search().value, words);
  }
});

test("with nothing in the catalog the search field is off, and so is Find", async t => {
  const { states, key } = await open(t, { apps: [], state: {} });
  assert.equal(states("Edit").Find, false);
  assert.equal(await key("f"), false);
});

// Both choices of shortcut key: Command, and Control (`registry.platform` "other").
for (const isControl of [false, true]) {
  test(`Reload and Show Sidebar run by their keys with ${isControl ? "Control" : "Command"}, from the field too`, async t => {
    const platform = isControl ? "other" : "mac";
    t.mock.getter(CommandRegistry.prototype, "platform", () => platform);
    let reloaded = 0;
    // A narrow window, which hides the sidebar.
    const store = { reload: () => reloaded++, isLoading: false, isStale: false };
    const live = { store, actions: { catalogs: {} }, total: 1, stateOf: () => "installed", selectionFor: () => undefined, updates: {} };
    const { key, field, states, ran } = await open(t, { live }, { width: 700 });
    assert.deepEqual(states("View"), { Reload: true, "Show Sidebar": true });
    for (const isInUse of [false, true]) {
      await field(isInUse);
      assert.equal(await key("r"), true);
      assert.equal(await key("s", { alt: true }), true);
      assert.deepEqual(states("View"), { Reload: true, "Hide Sidebar": true });
      assert.equal(await key("s", { alt: true }), true);
      assert.deepEqual(states("View"), { Reload: true, "Show Sidebar": true });
    }
    assert.equal(reloaded, 2);
  });
}

test("Reload is off with nothing to read, and a wide window's sidebar is not hidden", async t => {
  const { states, key } = await open(t);
  assert.deepEqual(states("View"), { Reload: false, "Hide Sidebar": false });
  assert.equal(await key("r"), false);
  assert.equal(await key("s", { alt: true }), false);
});
