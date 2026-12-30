// The avatar (src/avatar.tsx, T2594): its line's width at each size and its color on a screen and on a
// wallpaper, the initials while its picture loads and when it cannot be drawn, and that lock and
// sign-in say they stand on a wallpaper. The sources are compiled as an app is built and rendered with
// react-test-renderer: no native host, so a picture's load and failure are told to the element here.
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
// Inside the package (gitignored by node_modules), so `react` resolves from the workspace's node_modules.
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { Avatar } from "./src/avatar.tsx";
      export { LockPeople } from "./src/lockPeople.tsx";
      export { LockPerson } from "./src/lockPerson.tsx";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "avatar.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()], logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "avatar.mjs")).href);

function render(el) {
  let tree;
  act(() => {
    tree = create(el);
  });
  return tree;
}

const hosts = (tree, type) => tree.root.findAll(n => n.type === type);
const written = tree => hosts(tree, "text").flatMap(n => n.children).join("");
const avatar = (props = {}) => h(m.Avatar, { name: "Jamie Park", color: "#40789b", size: { d: 56, text: 21, line: 25 }, ...props });
const WIDTH = props => props.tw?.bw;
const COLORS = props => [props.tw.bc, props.tw.dark?.bc ?? props.tw.bc];
/** The line is the last view of the disc. */
const line = tree => hosts(tree, "view").at(-1).props;

test("the line is half a point below 56, 1 from 56, 1.5 from 96, 2 from 128", () => {
  const widths = [24, 32, 55, 56, 72, 95, 96, 127, 128, 160].map(d => [d, line(render(avatar({ size: { d, text: 10, line: 12 } })))]);
  assert.deepEqual(widths.map(([d, props]) => [d, WIDTH(props)]),
    [[24, 0.5], [32, 0.5], [55, 0.5], [56, 1], [72, 1], [95, 1], [96, 1.5], [127, 1.5], [128, 2], [160, 2]]);
});

test("on a screen the line is faint black in light and white in dark; on a wallpaper white in both", () => {
  assert.deepEqual(COLORS(line(render(avatar()))), ["#0000001a", "#ffffff4d"]);
  assert.deepEqual(COLORS(line(render(avatar({ isOnWallpaper: true })))), ["#ffffff4d", "#ffffff4d"]);
});

test("lock and sign-in stand on a wallpaper, and hand on the person's picture", () => {
  const picture = { path: "/pictures/jamie" };
  const person = render(h(m.LockPerson, { name: "Jamie Park", color: "#40789b", size: { d: 96, text: 36, line: 44 }, picture }));
  const people = render(h(m.LockPeople, {
    label: "People", people: ["a", "b"], chosen: "a", more: () => null, onChoose: () => {},
    entryOf: id => ({ name: id, color: "#40789b", label: id, picture }),
  }));
  for (const tree of [person, people]) {
    const images = hosts(tree, "image");
    assert.ok(images.length > 0);
    assert.equal(images[0].props.image.source, picture);
    const lines = hosts(tree, "view").filter(n => n.children.length === 0 && WIDTH(n.props) !== undefined);
    assert.equal(lines.length, images.length);
    for (const edge of lines) {
      assert.deepEqual(COLORS(edge.props), ["#ffffff4d", "#ffffff4d"]);
    }
  }
});

test("the initials stand while the picture loads, go when it is drawn, and stand when it cannot be", () => {
  assert.equal(hosts(render(avatar()), "image").length, 0);
  const tree = render(avatar({ picture: { path: "/pictures/jamie" } }));
  const image = () => hosts(tree, "image")[0];
  assert.equal(written(tree), "JP");
  act(() => image().props.onLoad({ width: 256, height: 256 }));
  assert.equal(written(tree), "");
  // The same picture in another object is the same picture.
  act(() => tree.update(avatar({ picture: { path: "/pictures/jamie" } })));
  assert.equal(written(tree), "");
  // Another one is waited for afresh, in an element of its own, so the one before is not drawn meanwhile.
  const before = image();
  act(() => tree.update(avatar({ picture: { path: "/pictures/sam" } })));
  assert.equal(written(tree), "JP");
  assert.notEqual(image(), before);
  act(() => image().props.onLoadFailed({ kind: "notFound", detail: "" }));
  assert.equal(written(tree), "JP");
});
