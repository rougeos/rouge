// What Option-Up and Option-Down do to a sidebar's rows (src/sidebar.tsx, T2060): what the app is
// asked to do. The sidebar is rendered with react-test-renderer, as menuRowKeys.test.mjs renders the
// menus: no native host. In the window: row_reorder_sidebar.py.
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
  stdin: { contents: `export { Sidebar } from "./src/sidebar.tsx"; export { native } from "@rouge-kit/react";`, resolveDir: pkg, loader: "ts" },
  outfile: join(dir, "sidebar.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()], logLevel: "error",
});
const { Sidebar, native } = await import(pathToFileURL(join(dir, "sidebar.mjs")).href);

const row = (id, extra) => ({ id, label: id, ...extra });
const SECTIONS = [
  { id: "favorites", title: "Favorites", items: [
    row("home", { isMovable: true }),
    // A child is not moved by the keys, whatever it says of itself.
    row("documents", { isMovable: true, children: [row("invoices", { isMovable: true })] }),
    row("fixed"),
    row("projects", { isMovable: true }),
    row("off", { isMovable: true, isDisabled: true }),
    row("away", { isMovable: true, isOpenable: false }),
  ] },
  { id: "more", title: "More", items: [row("other", { isMovable: true })] },
];

/** A sidebar, and what it asked of its app: moves, choices, and rows brought into view. */
function drawn(t, props) {
  const asked = [];
  const selected = [];
  const shown = [];
  t.mock.method(native, "show", (_node, place) => shown.push(place.visible ?? place));
  t.mock.method(native, "focus", () => {});
  let r;
  const element = (more) => h(Sidebar, {
    label: "Places", sections: SECTIONS, defaultExpanded: ["documents"],
    onReorder: (id, before) => asked.push(`${id}>${before ?? "end"}`), onSelect: (id) => selected.push(id), ...props, ...more,
  });
  act(() => { r = create(element(), { createNodeMock: () => ({}) }); });
  const tree = () => r.root.find((n) => typeof n.type === "string" && n.props.role === "tree");
  return {
    asked, selected, shown,
    key: (key, mods) => act(() => tree().props.onKeyDown({ key, alt: false, shift: false, cmd: false, ctrl: false, repeat: false, ...mods })),
    standsOn: () => tree().props["aria-activedescendant"],
    give: (sections) => act(() => r.update(element({ sections }))),
  };
}
const ALT = { alt: true };

test("Option-Up and Option-Down ask for the place above and below, and choose nothing", (t) => {
  const s = drawn(t, { selected: "documents" });
  s.key("ArrowUp", ALT);
  s.key("ArrowDown", ALT);
  // Down: past the next movable row, which the row that cannot move is not.
  assert.deepEqual(s.asked, ["documents>home", "documents>away"]);
  assert.deepEqual(s.selected, []);
  assert.deepEqual(s.shown, ["documents", "documents"]);
});

test("after the last movable row of its section is the end", (t) => {
  const s = drawn(t, { selected: "projects" });
  s.key("ArrowDown", ALT);
  assert.deepEqual(s.asked, ["projects>end"]);
});

test("at either end nothing is asked and nothing chosen, and the row is brought into view", (t) => {
  for (const [selected, key] of [["home", "ArrowUp"], ["other", "ArrowUp"], ["other", "ArrowDown"]]) {
    const s = drawn(t, { selected });
    s.key(key, ALT);
    assert.deepEqual([s.asked, s.selected, s.shown], [[], [], [selected]], `${selected} ${key}`);
  }
});

test("a row that opens nothing is moved where the keyboard stands on it", (t) => {
  const s = drawn(t, { defaultSelected: "projects" });
  // Past the disabled row, onto the one that opens nothing.
  s.key("ArrowDown");
  s.key("ArrowUp", ALT);
  assert.deepEqual(s.asked, ["away>projects"]);
  assert.deepEqual(s.selected, []);
  assert.equal(s.standsOn(), "sidebar-away");
});

test("with nothing selected, the moved row keeps the keyboard and is not chosen", (t) => {
  const s = drawn(t, {});
  s.key("ArrowDown", ALT);
  // Below the next movable row, and so before the one after it.
  assert.deepEqual(s.asked, ["home>projects"]);
  const [favorites, more] = SECTIONS;
  const [home, documents, fixed, ...rest] = favorites.items;
  s.give([{ ...favorites, items: [documents, fixed, home, ...rest] }, more]);
  assert.equal(s.standsOn(), "sidebar-home");
  assert.deepEqual(s.selected, []);
});

test("without onReorder, on a row that cannot move, on a child and with Shift they are the arrows", (t) => {
  for (const [props, mods, chosen] of [
    [{ selected: "projects", onReorder: undefined }, ALT, "fixed"],
    [{ selected: "fixed" }, ALT, "invoices"],
    [{ selected: "invoices" }, ALT, "documents"],
    [{ selected: "projects" }, { alt: true, shift: true }, "fixed"],
  ]) {
    const s = drawn(t, props);
    s.key("ArrowUp", mods);
    assert.deepEqual([s.asked, s.selected], [[], [chosen]], `${props.selected}`);
  }
});
