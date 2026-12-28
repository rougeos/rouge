// What the arrows do in the menus of a row (src/menuRow.tsx, menu.tsx, menuList.tsx), and that a Menu in no
// row is as it was. The sources are compiled as an app's and rendered with react-test-renderer: no native
// host, and each trigger stands 100 points after the one before. The order alone: menuRow.test.mjs. On the
// real bar: apps/shell-menubar/test/bar_walk.py.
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
  stdin: { contents: `export { Menu, MenuBar, MenuRow } from "./src/index.ts"; export { native } from "@rouge-kit/react";`, resolveDir: pkg, loader: "ts" },
  outfile: join(dir, "menuRow.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()], logLevel: "error",
});
const { Menu, MenuBar, MenuRow, native } = await import(pathToFileURL(join(dir, "menuRow.mjs")).href);

const LEVELS = [];
const SYSTEM = [{ value: "off", label: "Off", isDisabled: true }, { value: "sleep", label: "Sleep" }, { value: "more", label: "More", submenu: [{ value: "deep", label: "Deep" }] }];
const SOUND = [{ value: "volume", label: "Volume", level: 0.5, onLevel: (to) => LEVELS.push(to) }, { value: "speaker", label: "Speaker" }];
const WIFI = [{ value: "studio", label: "Studio" }];

const menu = (name, entries, more) => h(Menu, { key: name, label: name, entries, testID: name, trigger: h("view", null), onAction() {}, ...more });

/** The row drawn, with the system's menu opened by its request, as by the bar's key. */
function drawn(t, wrap) {
  LEVELS.length = 0;
  t.mock.method(native, "hasSystemMenus", () => false);
  t.mock.method(native, "rect", (node) => (node.at === undefined ? null : [node.at, 0, 50, 24]));
  // A title's place by its id: its element is asked for again at each drawing.
  const places = new Map();
  const placeOf = ({ testID = `box ${places.size}` }) => ({ at: places.get(testID) ?? places.set(testID, 100 * places.size).get(testID) });
  const tree = (openRequest) => wrap([menu("system", SYSTEM, { openRequest }), menu("sound", SOUND), menu("wifi", WIFI)]);
  let r;
  const options = { createNodeMock: (element) => (element.props.measure ? placeOf(element.props) : {}) };
  act(() => { r = create(tree(0), options); });
  act(() => r.update(tree(1)));
  const lists = () => r.root.findAll((n) => typeof n.type === "string" && n.props.role === "menu");
  return {
    // The first menu has the keys, and its submenus hear them from it.
    key: (key, repeat = false) => act(() => lists()[0].props.onKeyDown({ key, repeat, preventDefault() {}, stopPropagation() {} })),
    /** Each open menu: its name, what is said after it, and its chosen row. */
    open: () => lists().map(({ props }) => [String(props["aria-label"]), props["aria-description"] && String(props["aria-description"]), props["aria-activedescendant"]?.replace(/^.*-menu-/, "")]),
  };
}

const inRow = (menus) => h(MenuRow, null, menus);

test("Right opens the next menu with its first row chosen, and says its place", (t) => {
  const { key, open } = drawn(t, inRow);
  assert.deepEqual(open(), [["system", "1 of 3", "sleep"]]);
  key("ArrowLeft");
  assert.deepEqual(open(), [["wifi", "3 of 3", "studio"]]);
  key("ArrowRight");
  assert.deepEqual(open(), [["system", "1 of 3", "sleep"]]);
});

test("a menu that begins with a slider has no row chosen, so the arrows go on; Down gives them to the slider", (t) => {
  const { key, open } = drawn(t, inRow);
  key("ArrowRight");
  assert.deepEqual(open(), [["sound", "2 of 3", undefined]]);
  key("ArrowRight");
  key("ArrowLeft");
  assert.deepEqual([open()[0][0], LEVELS], ["sound", []]);
  key("ArrowDown");
  key("ArrowRight");
  key("ArrowLeft");
  assert.deepEqual([open(), LEVELS.length], [[["sound", "2 of 3", "volume"]], 2]);
  // Past the slider they go along the row again.
  key("ArrowDown");
  key("ArrowRight");
  assert.equal(open()[0][0], "wifi");
});

test("a submenu takes Right first, and then Right goes on", (t) => {
  const { key, open } = drawn(t, inRow);
  key("ArrowDown");
  key("ArrowRight");
  assert.deepEqual(open().map(([name]) => name), ["system", "More"]);
  key("ArrowLeft");
  assert.deepEqual(open().map(([name]) => name), ["system"]);
  key("ArrowRight");
  key("ArrowRight");
  assert.deepEqual(open().map(([name]) => name), ["sound"]);
});

test("an arrow held down goes one step", (t) => {
  const { key, open } = drawn(t, inRow);
  key("ArrowRight");
  key("ArrowRight", true);
  assert.equal(open()[0][0], "sound");
});

test("in no row, Left and Right do nothing and no place is said", (t) => {
  const { key, open } = drawn(t, (menus) => h("view", null, menus));
  key("ArrowRight");
  key("ArrowLeft");
  assert.deepEqual(open(), [["system", undefined, "sleep"]]);
});

test("a MenuBar in a row goes on to its neighbours from its ends; alone it goes round", (t) => {
  const bar = h(MenuBar, { key: "bar", menus: [{ title: "File", entries: WIFI }, { title: "Edit", entries: WIFI }], testID: "bar", title: () => h("view", null), onAction() {} });
  const { key, open } = drawn(t, ([system, ...rest]) => h(MenuRow, null, system, bar, ...rest));
  const names = ["ArrowRight", "ArrowRight", "ArrowRight", "ArrowLeft"].map((k) => { key(k); return open().map(([name]) => name).join(); });
  assert.deepEqual(names, ["File", "Edit", "sound", "Edit"]);
});
