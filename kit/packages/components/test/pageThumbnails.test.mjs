// Where pages of mixed shapes go (src/pageLayout.ts), and the thumbnails of them
// (src/pageThumbnails.tsx): what is mounted, marked, told and chosen. The drawn size and the keys of
// a real window are in pages.py.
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
      export { pageLayout } from "./src/pageLayout.ts";
      export { PageThumbnails } from "./src/pageThumbnails.tsx";
      export { fake, Fakes, native, useViewSize } from "@rouge-kit/react";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "pages.mjs"),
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
const m = await import(pathToFileURL(join(dir, "pages.mjs")).href);

const WIDE = { width: 800, height: 600 };
const TALL = { width: 600, height: 900 };

test("pages of mixed shapes: each as high as its own shape, one not read yet as the first", () => {
  const layout = m.pageLayout({ count: 3, shapes: new Map([[1, WIDE], [2, TALL]]), width: 600, gap: 8 });
  assert.deepEqual(layout.heights, [450, 900, 450]);
  assert.deepEqual(layout.tops, [0, 458, 1366, 1824]);
  assert.deepEqual(layout.size, { width: 600, height: 1816 });
  assert.deepEqual([0, 457, 458, 1365, 1366, 9000].map(layout.pageAt), [1, 1, 2, 2, 3, 3]);
  assert.deepEqual(layout.inView(458, 400), { first: 2, last: 2, page: 2 });
  assert.deepEqual(layout.inView(1416, 400), { first: 3, last: 3, page: 3 });
});

test("a page above that gets its shape moves nothing in view", () => {
  const was = m.pageLayout({ count: 3, shapes: new Map([[1, WIDE]]), width: 600, gap: 8 });
  const now = m.pageLayout({ count: 3, shapes: new Map([[1, WIDE], [2, TALL]]), width: 600, gap: 8 });
  // The start of the third page, and halfway down it.
  assert.equal(now.kept(was, was.tops[2]), now.tops[2]);
  assert.equal(now.kept(was, was.tops[2] + 229), now.tops[2] + 229);
});

test("a height no page passes, and room below each", () => {
  const layout = m.pageLayout({ count: 2, shapes: new Map([[1, WIDE], [2, TALL]]), width: 72, gap: 8, maxHeight: 96, below: 24 });
  assert.deepEqual(layout.heights, [54, 96]);
  assert.deepEqual(layout.tops, [0, 86, 214]);
});

function strip(props = {}) {
  const said = { chosen: [], looked: [] };
  const fakes = [m.fake(m.useViewSize, () => ({ width: 104, height: 200 }))];
  const given = { count: 100, shapes: new Map([[1, WIDE], [2, TALL]]), thumbnails: new Map([[1, { bytes: new Uint8Array(1) }]]), page: 1, label: "Thumbnails", testID: "t",
    onChoose: page => said.chosen.push(page), onLook: inView => said.looked.push(inView), ...props };
  const tree = more => h(m.Fakes, { fakes }, h(m.PageThumbnails, { ...given, ...more }));
  let r;
  act(() => { r = create(tree({}), { createNodeMock: () => null }); });
  const all = id => r.root.findAll(n => typeof n.type === "string" && n.props.testID === id);
  return { said, all, one: id => all(id)[0], show: more => act(() => r.update(tree(more))), unmount: () => act(() => r.unmount()) };
}

test("the thumbnails have their names, mark the page given, mount those near the view and choose on a press", () => {
  const p = strip();
  const label = n => n.props["aria-label"];
  assert.match(JSON.stringify(label(p.one("t-thumbnail-2"))), /Page/);
  assert.equal(p.one("t-thumbnail-1").props["aria-selected"], true);
  assert.equal(p.one("t-thumbnail-2").props["aria-selected"], false);
  assert.equal(p.one("t-thumbnail-1").props.focusable, false);
  assert.equal(p.one("t-thumbnail-40"), undefined);
  assert.deepEqual(p.said.looked, [{ first: 1, last: 2 }]);
  act(() => p.one("t-thumbnail-2").props.onPress());
  assert.deepEqual(p.said.chosen, [2]);
  p.show({ page: 2 });
  assert.equal(p.one("t-thumbnail-2").props["aria-selected"], true);
  p.unmount();
});

test("a focusable strip chooses with the arrows, Home and End, within the pages; another takes no key", () => {
  const p = strip({ isFocusable: true });
  const press = key => act(() => p.one("t-thumbnails").props.onKeyDown({ key }));
  ["ArrowUp", "ArrowDown", "End", "Home"].forEach(press);
  assert.deepEqual(p.said.chosen, [1, 2, 100, 1]);
  p.unmount();
  assert.equal(strip().one("t-thumbnails").props.onKeyDown, undefined);
});

const columnOf = count => m.pageLayout({ count, shapes: new Map([[1, WIDE], [2, TALL]]), width: 72, gap: 8, maxHeight: 96, below: 24 });

test("a column with fewer pages than the place was in: the place is its end, and with none its start", () => {
  const [long, short, none] = [columnOf(20), columnOf(5), columnOf(0)];
  assert.equal(short.kept(long, 1550), short.tops[5]);
  assert.equal(short.kept(long, long.tops[2]), short.tops[2]);
  assert.equal(long.kept(short, short.tops[4]), long.tops[4]);
  assert.equal(none.kept(long, 1550), 0);
  assert.equal(long.kept(none, 0), 0);
  assert.equal(none.kept(none, 0), 0);
});

test("a strip that stays mounted while other documents take its place keeps the marked page in sight", t => {
  let y = 0;
  t.mock.method(m.native, "show", (_, place) => { y = place.offset; });
  const fakes = [m.fake(m.useViewSize, () => ({ width: 104, height: 200 }))];
  const shapes = new Map([[1, WIDE], [2, TALL]]);
  const tree = (count, page) => h(m.Fakes, { fakes }, h(m.PageThumbnails, { count, page, shapes, thumbnails: new Map(), label: "Thumbnails", testID: "t", onChoose: () => {} }));
  let r;
  act(() => { r = create(tree(20, 15), { createNodeMock: () => ({}) }); });
  const scroll = to => act(() => { y = to; r.root.find(n => typeof n.type === "string" && n.props.testID === "t-thumbnails").props.onScroll({ x: 0, y: to }); });
  const inSight = (count, page, why) => {
    const { tops } = columnOf(count);
    assert.ok(y >= 0 && y <= Math.max(0, tops[count] - 8 - 200) + 0.5, `${why}: within the strip, ${y}`);
    assert.ok(tops[page - 1] >= y - 0.5 && tops[page] - 8 <= y + 200.5, `${why}: page ${page} in sight from ${y}`);
    const marked = r.root.findAll(n => typeof n.type === "string" && n.props.testID === `t-thumbnail-${page}`);
    assert.equal(marked.length, 1, `${why}: it is mounted`);
  };
  const show = (count, page) => act(() => r.update(tree(count, page)));
  inSight(20, 15, "at first");
  scroll(1550);
  show(5, 3);
  inSight(5, 3, "a shorter one at once");
  show(20, 15);
  scroll(1550);
  show(5, 15);
  assert.ok(y >= 0 && y <= columnOf(5).tops[5], `a page that is past the end: ${y}`);
  show(20, 1);
  scroll(1550);
  show(0, 1);
  show(5, 1);
  inSight(5, 1, "after none");
  show(0, 1);
  show(20, 1);
  scroll(1550);
  show(0, 1);
  show(20, 1);
  inSight(20, 1, "back to the long one");
  act(() => r.unmount());
});
