// What a parent gives a pressable control through PressableContext, and how usePressable merges
// it with the control's own props (src/usePressable.ts): the merge rule, the scope rule (the first
// pressable below takes it, nothing inside that one does), and a trigger of an app's own making.
// The sources are compiled with esbuild and the style compiler, as an app is built, and rendered
// with react-test-renderer: no native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const pkg = fileURLToPath(new URL("..", import.meta.url));
// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { usePressable, PressableContext, FocusReturnContext } from "./src/usePressable.ts";
      export { useForced, Preview } from "./src/preview.tsx";
      export { Button } from "./src/button.tsx";
      export { IconButton } from "./src/iconButton.tsx";
      export { Checkbox } from "./src/checkbox.tsx";
      export { JoinedButtons } from "./src/joinedButtons.tsx";
      export { Menu } from "./src/menu.tsx";
      export { Pressable } from "./src/pressable.tsx";
      export { tiwi } from "@rouge-kit/style";
      export { MenuBar } from "./src/menuBar.tsx";
      export { RadioGroup } from "./src/radioGroup.tsx";
      export { SegmentedControl } from "./src/segmentedControl.tsx";
      export { Switch } from "./src/switch.tsx";
      export { Select } from "./src/select.tsx";
      export { plus } from "@rouge-kit/icons";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "pressable.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "pressable.mjs")).href);

/** What usePressable returns for `input`, under `given` (nothing when undefined). */
function hostOf(input, given) {
  let host;
  const Probe = () => { host = m.usePressable(input); return null; };
  let r;
  act(() => { r = create(h(m.PressableContext.Provider, { value: given }, h(Probe))); });
  act(() => r.unmount());
  return host;
}

/** The elements of a rendered tree that carry `testID`. */
function byTestID(r, testID) {
  return r.root.findAll((n) => typeof n.type === "string" && n.props.testID === testID);
}

function render(el) {
  let r;
  act(() => { r = create(el); });
  return r;
}

test("with nothing given, a control's element takes its own props only", () => {
  // As the pressable() helper that usePressable replaced made them (checked equal while both existed).
  const press = () => {};
  const none = { "aria-description": undefined, "aria-pressed": undefined, "aria-expanded": undefined, "aria-haspopup": undefined, disabled: undefined, defaultAction: undefined, cancelAction: undefined, isDestructive: undefined, onTrack: undefined, onFocus: undefined, onBlur: undefined, forceState: undefined, readerFocus: undefined, testID: undefined, pressHold: undefined };
  assert.deepEqual(hostOf({ label: "Save", onPress: press }, undefined), { ...none, role: "button", "aria-label": "Save", focusable: true, onPress: press });
  assert.deepEqual(hostOf({ label: "Save", isDisabled: true, onPress: press }, undefined), { ...none, role: "button", "aria-label": "Save", disabled: true, focusable: false, onPress: undefined });
  assert.deepEqual(hostOf({ label: "Save", isDisabled: false, isDefault: true, testID: "save" }, undefined), { ...none, role: "button", "aria-label": "Save", disabled: false, focusable: true, defaultAction: true, onPress: undefined, testID: "save" });
  assert.deepEqual(hostOf({ label: "More", isOpen: true, popup: "menu", isCancel: true }, undefined), { ...none, role: "button", "aria-label": "More", "aria-expanded": true, "aria-haspopup": "menu", focusable: true, cancelAction: true, onPress: undefined });
  assert.deepEqual(hostOf({ label: "Bold", isPressed: true, role: "checkbox", forceState: ["press"] }, undefined), { ...none, role: "checkbox", "aria-label": "Bold", "aria-pressed": true, focusable: true, onPress: undefined });
});

test("a preview forces a state by the control's key, the menu's where a menu gave one", () => {
  const forced = { "wifi": ["press"], "clock": ["open"] };
  const hosted = (input, given) => {
    let host;
    const Probe = () => { host = m.usePressable(input); return null; };
    render(h(m.Preview, { forced }, h(m.Preview, undefined, h(m.PressableContext.Provider, { value: given }, h(Probe)))));
    return host;
  };
  assert.deepEqual(hosted({ label: "A", testID: "wifi" }).forceState, ["press"]);
  assert.deepEqual(hosted({ label: "A", testID: "wifi-item" }, { testID: "wifi" }).forceState, ["press"]);
  assert.equal(hosted({ label: "A", testID: "clock" })["aria-expanded"], true);
  assert.equal(hosted({ label: "A", testID: "other" }).forceState, undefined);
  // Outside a preview nothing is forced.
  assert.equal(hostOf({ label: "A", testID: "wifi" }, undefined).forceState, undefined);
});

test("a control that has the focus gives it back as it goes or is disabled, and only then", () => {
  let returned = 0;
  const giveBack = () => { returned += 1; };
  const page = (child) => h(m.FocusReturnContext.Provider, { value: giveBack }, child);
  const again = (props) => h(m.Button, { testID: "again", ...props }, "Try Again");
  const element = (r) => byTestID(r, "again")[0].props;
  const cases = [
    // [what happens, the focus before it, what is rendered next, times the focus is given back]
    ["goes with the focus", ["onFocus"], undefined, 1],
    ["is disabled with the focus", ["onFocus"], again({ isDisabled: true }), 1],
    ["goes without it", [], undefined, 0],
    ["goes after the focus left it", ["onFocus", "onBlur"], undefined, 0],
    ["renders again with the focus", ["onFocus"], again({ isPressed: true, onPress: () => {} }), 0],
  ];
  for (const [name, events, next, want] of cases) {
    returned = 0;
    const r = render(page(again({})));
    act(() => { for (const e of events) element(r)[e](); });
    act(() => r.update(page(next)));
    assert.equal(returned, want, name);
    act(() => r.unmount());
  }
});

test("the control's own press runs, then the parent's; the same for a held pointer", () => {
  const order = [];
  const host = hostOf(
    { label: "Edit", onPress: () => order.push("own press"), onTrack: () => order.push("own track") },
    { onPress: () => order.push("parent press"), onTrack: () => order.push("parent track") },
  );
  host.onPress();
  host.onTrack({ phase: "down" });
  assert.deepEqual(order, ["own press", "parent press", "own track", "parent track"]);
  // Either alone is passed as it is.
  const parentOnly = () => {};
  assert.equal(hostOf({ label: "Edit" }, { onPress: parentOnly }).onPress, parentOnly);
});

test("where the surface never has the keyboard the parent says which control the keys are on: it has the ring", () => {
  const host = (hasKeys) => hostOf({ label: "Restart" }, { hasKeys });
  assert.deepEqual([host(true).forceState, host(true).readerFocus], [["focus"], true]);
  assert.deepEqual([host(false).forceState, host(false).readerFocus], [undefined, false]);
});

test("a disabled control fires neither, whichever of the two disabled it", () => {
  for (const [own, given] of [[true, false], [false, true]]) {
    const host = hostOf({ label: "Edit", isDisabled: own, onPress: () => {} }, { isDisabled: given, onPress: () => {}, onTrack: () => {} });
    assert.equal(host.onPress, undefined);
    assert.equal(host.onTrack, undefined);
    assert.equal(host.disabled, true);
    assert.equal(host.focusable, false);
  }
});

test("the parent's open state, popup and key win; the control's name, role and states stay", () => {
  const host = hostOf(
    { label: "Edit", role: "checkbox", isPressed: true, isDefault: true, popup: "dialog", testID: "own" },
    { isOpen: true, popup: "menu", testID: "menu-key" },
  );
  assert.equal(host["aria-expanded"], true);
  assert.equal(host["aria-haspopup"], "menu");
  assert.equal(host.testID, "menu-key");
  assert.equal(host["aria-label"], "Edit");
  assert.equal(host.role, "checkbox");
  assert.equal(host["aria-pressed"], true);
  assert.equal(host.defaultAction, true);
  // Open by itself stays open under a parent that is closed.
  assert.equal(hostOf({ label: "Edit", isOpen: true }, { isOpen: false, popup: "menu" })["aria-expanded"], true);
});

test("what a parent gives reaches the first pressable control below it, and nothing inside that one", () => {
  const given = { isOpen: true, popup: "menu", testID: "given", onPress: () => {} };
  let inner;
  const Probe = () => { inner = m.usePressable({ label: "Inner" }); return null; };
  for (const [control, drawsChildren] of [
    [h(m.Button, null, "Outer", h(Probe)), true],
    [h(m.IconButton, { icon: m.plus, label: "Outer" }, h(Probe)), false],
    [h(m.Checkbox, { label: "Outer" }, h(Probe)), true],
  ]) {
    inner = undefined;
    const r = render(h(m.PressableContext.Provider, { value: given }, control));
    const [outer] = byTestID(r, "given");
    assert.ok(outer, `${control.type.name ?? "control"} took what was given`);
    assert.equal(outer.props["aria-haspopup"], "menu");
    assert.equal(inner !== undefined, drawsChildren);
    if (inner) {
      assert.equal(inner.testID, undefined);
      assert.equal(inner["aria-haspopup"], undefined);
      assert.equal(inner.onPress, undefined);
    }
    act(() => r.unmount());
  }
  // A joined member takes it through its button.
  const r = render(h(m.PressableContext.Provider, { value: given }, h(m.JoinedButtons, { label: "Group" }, h(m.Button, null, "Joined"))));
  assert.equal(byTestID(r, "given").length, 1);
  act(() => r.unmount());
});

test("a menu's trigger is an ordinary button, which opens the menu; a menu in a trigger gives its own", () => {
  const r = render(h(m.Menu, { label: "Edit", testID: "edit", entries: [{ label: "Undo", value: "undo" }], onAction: () => {}, trigger: h(m.Button, null, "Edit") }));
  const [button] = byTestID(r, "edit");
  assert.equal(button.props["aria-haspopup"], "menu");
  assert.equal(button.props["aria-expanded"], false);
  assert.equal(byTestID(r, "edit-menu").length, 0);
  act(() => button.props.onPress());
  assert.equal(byTestID(r, "edit").at(0).props["aria-expanded"], true);
  assert.equal(byTestID(r, "edit-menu").length, 1);
  act(() => r.unmount());

  // A menu whose trigger is a menu: the inner menu's trigger takes the inner menu's, not the outer's.
  const nested = render(h(m.Menu, { label: "Outer", testID: "outer", entries: [], onAction: () => {}, trigger:
    h(m.Menu, { label: "Inner", testID: "inner", entries: [], onAction: () => {}, trigger: h(m.Button, null, "Inner") }) }));
  assert.equal(byTestID(nested, "inner").length, 1);
  assert.equal(byTestID(nested, "outer").length, 0);
  act(() => nested.unmount());
});

test("a menu says when it opens and closes, also when it goes from the screen while open", () => {
  const told = [];
  const menu = () => h(m.Menu, { label: "Edit", testID: "edit", entries: [{ label: "Undo", value: "undo" }], onAction: () => {}, onOpenChange: (isOpen) => told.push(isOpen), trigger: h(m.Button, null, "Edit") });
  const r = render(menu());
  const press = () => act(() => byTestID(r, "edit")[0].props.onPress());
  const list = () => r.root.find((n) => typeof n.type !== "string" && n.props.onPick !== undefined);
  assert.deepEqual(told, []);
  press();
  assert.deepEqual(told, [true]);
  act(() => list().props.onClose());
  assert.deepEqual(told, [true, false]);
  press();
  act(() => list().props.onPick("undo"));
  assert.deepEqual(told, [true, false, true, false]);
  press();
  act(() => r.unmount());
  assert.deepEqual(told, [true, false, true, false, true, false]);
});

test("a trigger of an app's own making opens the menu the same way: a Pressable, or usePressable by name", () => {
  // A Pressable in the app's own look.
  const r1 = render(h(m.Menu, { label: "Filters", testID: "filters", entries: [{ label: "Open", value: "open" }], onAction: () => {}, trigger: h(m.Pressable, { label: "Filters" }, "Filters") }));
  const [element] = byTestID(r1, "filters");
  assert.equal(element.props["aria-label"], "Filters");
  assert.equal(element.props["aria-haspopup"], "menu");
  assert.equal(element.props.focusable, true);
  act(() => element.props.onPress());
  assert.equal(byTestID(r1, "filters-menu").length, 1);
  assert.equal(byTestID(r1, "filters").at(0).props["aria-expanded"], true);
  act(() => r1.unmount());
  // An element that cannot be a Pressable (not a view): the hook's result passed by name.
  const Chip = (props) => {
    const host = m.usePressable({ label: props.label });
    return h("view", { role: host.role, "aria-label": host["aria-label"], "aria-expanded": host["aria-expanded"], "aria-haspopup": host["aria-haspopup"], focusable: host.focusable, onPress: host.onPress, onTrack: host.onTrack, testID: host.testID });
  };
  const r = render(h(m.Menu, { label: "Filters", testID: "filters", entries: [{ label: "Open", value: "open" }], onAction: () => {}, trigger: h(Chip, { label: "Filters" }) }));
  const [chip] = byTestID(r, "filters");
  assert.equal(chip.props["aria-label"], "Filters");
  assert.equal(chip.props["aria-haspopup"], "menu");
  act(() => chip.props.onPress());
  assert.equal(byTestID(r, "filters-menu").length, 1);
  assert.equal(byTestID(r, "filters").at(0).props["aria-expanded"], true);
  act(() => r.unmount());
});

test("a menu bar's titles are ordinary pressable controls, each opening its own menu", () => {
  const menus = [{ title: "File", entries: [{ label: "Close", value: "close" }] }, { title: "Edit", entries: [{ label: "Undo", value: "undo" }] }];
  const r = render(h(m.MenuBar, { menus, testID: "bar", onAction: () => {}, title: (menu) => h(m.Button, null, menu.title) }));
  const [file] = byTestID(r, "bar-file");
  const [edit] = byTestID(r, "bar-edit");
  assert.equal(file.props["aria-haspopup"], "menu");
  assert.equal(edit.props["aria-label"], "Edit");
  act(() => edit.props.onPress());
  assert.equal(byTestID(r, "bar-edit-menu").length, 1);
  assert.equal(byTestID(r, "bar-edit").at(0).props["aria-expanded"], true);
  assert.equal(byTestID(r, "bar-file").at(0).props["aria-expanded"], false);
  act(() => r.unmount());
});

test("a menu bar whose menus are asked for as they open: the one before stays until the next is here, and takes no choice", () => {
  const [told, chosen] = [[], []];
  const row = (value) => [{ label: value, value }];
  const bar = (file, edit, more = {}) => h(m.MenuBar, {
    menus: [{ id: "1", title: "File", entries: file }, ...(edit === null ? [] : [{ id: "2", title: "File", entries: edit }])],
    testID: "bar", title: (menu) => h(m.Button, null, menu.title), onAction: (value) => chosen.push(value), onOpenChange: (id) => told.push(id), ...more,
  });
  const r = render(bar(undefined, undefined));
  const list = () => r.root.findAll((n) => typeof n.type !== "string" && n.props.onPick !== undefined);
  const drawn = () => ["1", "2"].filter((id) => byTestID(r, `bar-${id}-menu`).length === 1);
  const lit = () => ["1", "2"].filter((id) => byTestID(r, `bar-${id}`)[0]?.props["aria-expanded"]);
  const press = (id) => act(() => byTestID(r, `bar-${id}`)[0].props.onPress());
  assert.deepEqual(told, []);
  press("1");
  assert.deepEqual([told, lit(), drawn()], [["1"], ["1"], []]);
  act(() => r.update(bar(row("new"), undefined)));
  assert.deepEqual(drawn(), ["1"]);
  // The second, of the same title: the app has closed the first by now, and has nothing of the second.
  press("2");
  act(() => r.update(bar(undefined, undefined)));
  assert.deepEqual([told, lit(), drawn()], [["1", "2"], ["2"], ["1"]]);
  act(() => list()[0].props.onPick("new"));
  assert.deepEqual([chosen, lit()], [[], ["2"]]);
  act(() => r.update(bar(undefined, row("cut"))));
  assert.deepEqual(drawn(), ["2"]);
  act(() => list()[0].props.onPick("cut"));
  assert.deepEqual([chosen, told, drawn()], [["cut"], ["1", "2", undefined], []]);
  // One that goes from the bar while it is open is closed, and stays so when it is back.
  press("2");
  act(() => r.update(bar(undefined, null)));
  act(() => r.update(bar(undefined, row("cut"))));
  assert.deepEqual([told.slice(3), lit(), drawn()], [["2", undefined], [], []]);
  press("1");
  act(() => r.unmount());
  assert.deepEqual(told.slice(5), ["1", undefined]);
});

test("a group of options is not one control: none of its options takes what a parent gives", () => {
  const given = { isOpen: true, popup: "menu", testID: "given", onPress: () => { throw new Error("the parent's press ran"); } };
  const options = [{ value: "a", label: "A" }, { value: "b", label: "B" }];
  for (const group of [
    h(m.RadioGroup, { label: "Group", options, value: "a", testID: "group", onChange: () => {} }),
    h(m.SegmentedControl, { label: "Group", options, value: "a", testID: "group", onChange: () => {} }),
  ]) {
    const r = render(h(m.PressableContext.Provider, { value: given }, group));
    assert.equal(byTestID(r, "given").length, 0);
    const [b] = byTestID(r, "group-b");
    assert.equal(b.props["aria-haspopup"], undefined);
    act(() => b.props.onPress());
    act(() => r.unmount());
  }
});

test("the other pressable controls take what a parent gives: a switch and a select's trigger", () => {
  const given = { isOpen: true, popup: "menu", testID: "given", onPress: () => {} };
  for (const control of [
    h(m.Switch, { label: "Wi-Fi", isChecked: false, onChange: () => {} }, "Wi-Fi"),
    h(m.Select, { label: "Size", options: [{ value: "s", label: "Small" }], value: "s", onChange: () => {} }),
  ]) {
    const r = render(h(m.PressableContext.Provider, { value: given }, control));
    const found = r.root.findAll((n) => typeof n.type === "string" && n.props["aria-haspopup"] === "menu");
    assert.equal(found.length, 1);
    act(() => r.unmount());
  }
});

test("a Pressable's element is what usePressable makes, with its own few props after", () => {
  let expected;
  const Probe = () => { expected = m.usePressable({ label: "Tile", testID: "tile", hasPressHold: true, onPress: press }); return null; };
  const press = () => {};
  const r0 = render(h(Probe));
  act(() => r0.unmount());
  const r = render(h(m.Pressable, { label: "Tile", testID: "tile", isSelected: true, isFocusable: false, keys: ["Delete"], onPress: press }));
  const [element] = byTestID(r, "tile");
  for (const [k, v] of Object.entries(expected)) if (k !== "focusable") assert.deepEqual(element.props[k], v, k);
  assert.equal(element.props.focusable, false);
  assert.equal(element.props["aria-selected"], true);
  assert.deepEqual(element.props.keys, ["Delete"]);
  act(() => r.unmount());
});

test("a short click is held by buttons and pressables, and by nothing that shows it another way", () => {
  for (const [control, seconds] of [
    [h(m.Button, { testID: "it" }, "Go"), 0.08],
    [h(m.IconButton, { testID: "it", icon: m.plus, label: "Add" }), 0.08],
    [h(m.Pressable, { testID: "it", label: "Tile" }), 0.08],
    [h(m.Pressable, { testID: "it", label: "Tile", hasPressHold: false }), undefined],
    [h(m.Switch, { testID: "it", label: "On" }), undefined],
    [h(m.Checkbox, { testID: "it", label: "On" }), undefined],
  ]) {
    const r = render(control);
    assert.equal(byTestID(r, "it")[0].props.pressHold, seconds);
    act(() => r.unmount());
  }
});

test("a Pressable that is a toggle reports pressed when on and not when off", () => {
  for (const isPressed of [true, false]) {
    const r = render(h(m.Pressable, { label: "Wi-Fi", testID: "tile", isPressed, onPress: () => {} }));
    const [element] = byTestID(r, "tile");
    assert.equal(element.props["aria-pressed"], isPressed);
    act(() => r.unmount());
  }
  const r = render(h(m.Pressable, { label: "Open", testID: "plain", onPress: () => {} }));
  assert.equal(byTestID(r, "plain")[0].props["aria-pressed"], undefined);
  act(() => r.unmount());
});

test("a menu's least width is its first list's, not a submenu's", () => {
  const entries = [{ value: "more", label: "More", submenu: [{ value: "one", label: "One" }] }];
  const r = render(h(m.Preview, undefined, h(m.Menu, { label: "Wi-Fi", entries, minWidth: 260, defaultSubmenu: "more", testID: "wifi", trigger: h(m.Button, undefined, "Wi-Fi"), onAction: () => {} })));
  assert.deepEqual(byTestID(r, "wifi-menu")[0].props.style, { min_w: 260 });
  assert.equal(byTestID(r, "wifi-menu-more-menu")[0].props.style, undefined);
  act(() => r.unmount());
});
