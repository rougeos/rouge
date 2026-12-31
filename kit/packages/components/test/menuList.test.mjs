// Which row of a menu is lit and which submenu is open (src/menuList.tsx; T1124), with the clock in
// the test's hands: a submenu opens and closes by timers, and the pointer can reach another row
// after a timer has ended and before React has drawn what it did, a gap that a run in a real window
// seldom meets. The sources are compiled with esbuild and the style compiler, as an app is built, and
// rendered with react-test-renderer: no native host. The same with a real pointer, and its way toward an
// open submenu: submenu_checks in test/behaviour.py.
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
  stdin: {
    contents: `
      export { MenuList } from "./src/menuList.tsx";
      export { SUBMENU_OPEN_MS, SUBMENU_GRACE_MS } from "./src/menu-entry.ts";
      export { native } from "@rouge-kit/react";`,
    resolveDir: pkg, loader: "ts",
  },
  outfile: join(dir, "menuList.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()], logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "menuList.mjs")).href);

const ENTRIES = [
  { value: "share", label: "Share", submenu: [{ value: "mail", label: "Mail" }] },
  { value: "rename", label: "Rename" },
];

/** A menu the pointer has moved over, with the submenu of Share, and what a test does with the
 *  pointer and the clock. Nothing is drawn, so no row has a place: a row the pointer reaches with a
 *  submenu open waits SUBMENU_GRACE_MS for the highlight. */
async function menu(t) {
  t.mock.timers.enable({ apis: ["setTimeout", "setInterval"] });
  t.mock.method(m.native, "hasSystemMenus", () => false);
  t.mock.method(m.native, "rect", () => null);
  // What a list asks as its rows come into view: there is no host to scroll.
  t.mock.method(m.native, "reveal", () => {});
  let r;
  act(() => {
    r = create(h(m.MenuList, {
      label: "File", entries: ENTRIES, role: "menu", overlay: { anchor: "file", modal: true }, size: "regular", testID: "file",
      onPick() {}, onClose() {},
    }), { createNodeMock: () => ({}) });
  });
  const host = (id) => r.root.findAll((n) => typeof n.type === "string" && n.props.testID === id)[0]?.props;
  const tick = (ms) => t.mock.timers.tick(ms);
  /** Everything in `steps` happens before React draws any of it. */
  const together = (steps) => {
    const share = host("file-share").onHoverChange, rename = host("file-rename").onHoverChange;
    return act(async () => steps({ share, rename, tick }));
  };
  await act(async () => host("file").onPointerMove({ x: 5, y: 5 }));
  return {
    together,
    state: () => ({
      lit: ENTRIES.map((e) => e.value).filter((v) => host(`file-${v}`).highlighted),
      open: !!host("file-share-menu"),
    }),
    end: () => act(() => r.unmount()),
  };
}

test("a row's submenu opens once the pointer has rested on it, and closes for the row the pointer goes to", async (t) => {
  const f = await menu(t);
  await f.together((e) => { e.share(true); e.tick(m.SUBMENU_OPEN_MS - 1); });
  assert.deepEqual(f.state(), { lit: ["share"], open: false });
  await f.together((e) => e.tick(1));
  assert.deepEqual(f.state(), { lit: ["share"], open: true });
  await f.together((e) => { e.share(false); e.rename(true); });
  assert.deepEqual(f.state(), { lit: ["share"], open: true }, "the row waits, in case the pointer is on its way to the submenu");
  await f.together((e) => e.tick(m.SUBMENU_GRACE_MS));
  assert.deepEqual(f.state(), { lit: ["rename"], open: false });
  f.end();
});

test("a pointer that goes to another row as the submenu opens finds it open, as a moment later", async (t) => {
  const f = await menu(t);
  await f.together((e) => e.share(true));
  await f.together((e) => { e.tick(m.SUBMENU_OPEN_MS); e.share(false); e.rename(true); });
  assert.deepEqual(f.state(), { lit: ["share"], open: true }, "one of the two rows, not the submenu of one beside the highlight of the other");
  await f.together((e) => e.tick(m.SUBMENU_GRACE_MS));
  assert.deepEqual(f.state(), { lit: ["rename"], open: false });
  f.end();
});

test("a pointer that leaves the menu as the submenu opens leaves its row lit", async (t) => {
  const f = await menu(t);
  await f.together((e) => e.share(true));
  await f.together((e) => { e.tick(m.SUBMENU_OPEN_MS); e.share(false); });
  assert.deepEqual(f.state(), { lit: ["share"], open: true });
  f.end();
});

test("a pointer that comes back to a row as its submenu closes lights the row, and opens the submenu again", async (t) => {
  const f = await menu(t);
  await f.together((e) => e.share(true));
  await f.together((e) => e.tick(m.SUBMENU_OPEN_MS));
  await f.together((e) => { e.share(false); e.rename(true); });
  await f.together((e) => { e.tick(m.SUBMENU_GRACE_MS); e.rename(false); e.share(true); });
  assert.deepEqual(f.state(), { lit: ["share"], open: false });
  await f.together((e) => e.tick(m.SUBMENU_OPEN_MS));
  assert.deepEqual(f.state(), { lit: ["share"], open: true });
  f.end();
});

/** A menu with an alternate (T2541), its picks, and what a test does with the Option key. */
async function alternates(t) {
  t.mock.method(m.native, "hasSystemMenus", () => false);
  t.mock.method(m.native, "rect", () => null);
  // What a list asks as its rows come into view: there is no host to scroll.
  t.mock.method(m.native, "reveal", () => {});
  const picked = [], drawn = [];
  t.mock.method(m.native, "afterDrawn", (_node, then) => void drawn.push(then));
  const entries = [{ value: "quit", label: "Quit", alternate: { value: "force", label: "Force Quit", isDestructive: true } }, { value: "keep", label: "Keep" }];
  let r;
  act(() => {
    r = create(h(m.MenuList, {
      label: "App", entries, role: "menu", overlay: { anchor: "app", modal: true }, size: "regular", testID: "app",
      onPick: (v) => picked.push(v), onClose() {},
    }), { createNodeMock: () => ({}) });
  });
  const host = (id) => r.root.findAll((n) => typeof n.type === "string" && n.props.testID === id)[0]?.props;
  return {
    picked,
    option: (isHeld) => act(async () => host("app").onAltKey(isHeld)),
    key: (key) => act(async () => host("app").onKeyDown({ key })),
    press: () => act(async () => host("app-quit").onPress({})),
    drawn: () => act(async () => drawn.splice(0).forEach((then) => then())),
    row: () => host("app-quit")["aria-label"],
    end: () => act(() => r.unmount()),
  };
}

test("an alternate is shown while Option is held, and a press chooses what is shown", async (t) => {
  const f = await alternates(t);
  assert.equal(f.row(), "Quit");
  await f.option(true);
  assert.equal(f.row(), "Force Quit");
  await f.press();
  await f.drawn();
  assert.deepEqual(f.picked, ["force"]);
  f.end();
});

test("an alternate goes as Option is let go, and the item is chosen", async (t) => {
  const f = await alternates(t);
  await f.option(true);
  await f.option(false);
  assert.equal(f.row(), "Quit");
  await f.press();
  await f.drawn();
  assert.deepEqual(f.picked, ["quit"]);
  f.end();
});

test("a highlighted row changes under Option, Return chooses what it shows, and it keeps that as it leaves", async (t) => {
  const f = await alternates(t);
  await f.key("ArrowDown");
  await f.option(true);
  await f.key("Enter");
  await f.option(false);
  // (On macOS a choice by a key does not wait for a blink: the menu has gone.)
  if (process.platform !== "darwin") assert.equal(f.row(), "Force Quit", "the row that was chosen does not change as the menu leaves");
  await f.drawn();
  assert.deepEqual(f.picked, ["force"]);
  f.end();
});
