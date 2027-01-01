// The menus of a group follow the pointer among themselves (src/menuGroup.tsx, menu-group.ts,
// menuLiveTitles.tsx): compiled as an app's and rendered with react-test-renderer, as menuRowKeys.test.mjs. No
// native host, and each element with `measure` stands 100 points after the one before. On the real bar, with the
// pointer and a held press: desktop/apps/shell-menubar/test/app_menus.py and bar_walk.py.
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
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: { contents: `export { Menu, MenuBar, MenuGroup, Pressable } from "./src/index.ts"; export { native } from "@rouge-kit/react";`, resolveDir: pkg, loader: "ts" },
  outfile: join(dir, "menuGroup.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()], logLevel: "error",
});
const { Menu, MenuBar, MenuGroup, Pressable, native } = await import(pathToFileURL(join(dir, "menuGroup.mjs")).href);

const ROWS = [{ value: "one", label: "One" }];
const menu = (name, more) => h(Menu, { key: name, label: name, entries: ROWS, testID: name, trigger: h("view", null), onAction() {}, ...more });
const bar = (more) => h(MenuBar, { key: "bar", menus: [{ title: "File", entries: ROWS }, { title: "Edit", entries: ROWS }], testID: "bar", title: () => h("view", null), onAction() {}, ...more });

/** A group of a Menu and a MenuBar, and a Menu outside it; `first` is opened by its request. */
function drawn(t, { first = "system", barMore } = {}) {
  t.mock.method(native, "hasSystemMenus", () => false);
  t.mock.method(native, "rect", (node) => [node.at, 0, 50, 24]);
  t.mock.method(native, "reveal", () => {});
  const places = new Map();
  const placeOf = ({ testID = `box ${places.size}` }) => ({ at: places.get(testID) ?? places.set(testID, 100 * places.size).get(testID) });
  const tree = (request) => h("view", null,
    h(MenuGroup, null, menu("system", { openRequest: first === "system" ? request : 0 }), bar({ openRequest: first === "bar" ? request : 0, ...barMore })),
    menu("sound", { openRequest: first === "sound" ? request : 0 }));
  let r;
  const options = { createNodeMock: (element) => (element.props.measure ? placeOf(element.props) : {}) };
  act(() => { r = create(tree(0), options); });
  act(() => r.update(tree(1)));
  const hosts = (is) => r.root.findAll((n) => typeof n.type === "string" && is(n.props));
  const live = () => hosts((p) => /-live$/.test(p.testID ?? ""));
  const area = (key) => live().find((n) => n.props.testID === `${key}-live`).props;
  return {
    open: () => hosts((p) => p.role === "menu").map((n) => String(n.props["aria-label"])),
    areas: () => live().map((n) => n.props.testID.replace(/-live$/, "")).sort(),
    over: (key) => act(() => area(key).onHoverChange(true)),
    press: (key) => act(() => area(key).onPress()),
  };
}

const GROUP = ["bar-edit", "bar-file", "system"];

test("with a menu of the group open, the pointer on another of it opens that one alone", (t) => {
  const { open, areas, over } = drawn(t);
  assert.deepEqual([open(), areas()], [["system"], GROUP]);
  const seen = ["bar-file", "bar-edit", "system", "bar-edit", "bar-file", "system", "system"].map((key) => { over(key); return open().join(); });
  assert.deepEqual(seen, ["File", "Edit", "system", "Edit", "File", "system", "system"]);
});

test("a press on another switches to it, and on the open one's closes", (t) => {
  const { open, press } = drawn(t);
  press("bar-edit");
  assert.deepEqual(open(), ["Edit"]);
  press("system");
  assert.deepEqual(open(), ["system"]);
  press("system");
  assert.deepEqual(open(), []);
});

test("a menu outside the group lays nothing over the bar", (t) => {
  const { open, areas } = drawn(t, { first: "sound" });
  assert.deepEqual([open(), areas()], [["sound"], []]);
});

test("titles that take no press are no part of the group", (t) => {
  const { areas } = drawn(t, { barMore: { isDisabled: true } });
  assert.deepEqual(areas(), ["system"]);
});

// One pointer is held from the first menu's trigger to a row of the second's: the second hears it.
test("a press held from one menu of the group to another chooses a row there", (t) => {
  t.mock.method(native, "hasSystemMenus", () => false);
  t.mock.method(native, "reveal", () => {});
  t.mock.method(native, "afterDrawn", (node, run) => run());
  t.mock.method(native, "value", () => 0);
  // The two triggers side by side, and under them the menu that is open with its one row.
  const AT = { "system-at": [0, 0, 50, 24], "bar-file-at": [100, 0, 50, 24] };
  t.mock.method(native, "rect", (node) => AT[node.testID] ?? [0, 100, 300, 24]);
  const chosen = [];
  const trigger = h(Pressable, { label: "system", onPress() {} });
  const tree = h(MenuGroup, null,
    h(Menu, { label: "system", entries: ROWS, testID: "system", trigger, onAction: (v) => chosen.push(`system ${v}`) }),
    h(MenuBar, { menus: [{ title: "File", entries: ROWS }], testID: "bar", title: () => h("view", null), onAction: (v) => chosen.push(`File ${v}`) }));
  let r;
  act(() => { r = create(tree, { createNodeMock: (element) => ({ testID: element.props.testID }) }); });
  const track = r.root.findAll((n) => typeof n.type === "string" && n.props.onTrack)[0].props.onTrack;
  const move = (phase, x, y) => act(() => track({ phase, x: 10, y: 10, dx: x - 10, dy: y - 10, canceled: false }));
  move("down", 10, 10);
  move("move", 110, 10);
  move("move", 110, 110);
  move("up", 110, 110);
  assert.deepEqual(chosen, ["File one"]);
});
