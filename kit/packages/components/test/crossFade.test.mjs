// CrossFade's rules (src/crossFade.tsx; T318), on the tree React renders: what makes a change (a
// text keyed by itself, an element by contentKey), that only a layer made by a change enters (the
// first render, and a mount in a later commit, are at rest), every change at once (also one during
// a cross-fade, T342), the accessible name, and the styles the props give. Compiled with esbuild and the style compiler,
// as an app is built, and rendered with react-test-renderer: no native host. What is drawn (the
// fade, the blur, where the leaving layer stands) is in test/cross_fade.py.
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
  stdin: { contents: `export { CrossFade } from "./src/crossFade.tsx";`, resolveDir: pkg, loader: "ts" },
  outfile: join(dir, "crossFade.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()], logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "crossFade.mjs")).href);

/** The rendered box and its one layer. */
function parts(r) {
  const box = r.toJSON();
  const layers = (box.children ?? []).filter((c) => typeof c === "object");
  assert.equal(layers.length, 1, "one layer at a time in the tree");
  return { box, layer: layers[0] };
}

function textOf(node) {
  return (node.children ?? []).map((c) => (typeof c === "string" ? c : textOf(c))).join("");
}

function render(el) {
  let r;
  act(() => { r = create(el); });
  return r;
}

const cf = (props, children) => h(m.CrossFade, { testID: "cf", ...props }, children);

test("a text is keyed by itself: the same text keeps its layer, a new one makes a layer that enters", () => {
  const r = render(cf({}, "Morning"));
  let { box, layer } = parts(r);
  assert.equal(layer.props.testID, "cf-0");
  assert.equal(layer.props.tw.enter, undefined, "the first render is at rest");
  assert.equal(layer.props.tw.exit, "fade");
  assert.equal(box.props["aria-label"], "Morning");
  act(() => r.update(cf({}, "Morning")));
  assert.equal(parts(r).layer.props.testID, "cf-0");
  act(() => r.update(cf({}, "Evening")));
  ({ box, layer } = parts(r));
  assert.equal(layer.props.testID, "cf-1");
  assert.equal(layer.props.tw.enter, "fade");
  assert.equal(textOf(layer), "Evening");
  assert.equal(box.props["aria-label"], "Evening");
  // A number is a text too.
  const n = render(cf({}, 3));
  act(() => n.update(cf({}, 4)));
  assert.equal(parts(n).layer.props.testID, "cf-1");
});

test("an element is keyed by contentKey: new children under the same key update the layer in place", () => {
  const el = (key, word) => cf({ contentKey: key, label: word }, h("view", { testID: "inner" }, word));
  const r = render(el("a", "one"));
  act(() => r.update(el("a", "two")));
  let { box, layer } = parts(r);
  assert.equal(layer.props.testID, "cf-0", "same key: no cross-fade");
  assert.equal(textOf(layer), "two");
  assert.equal(box.props["aria-label"], "two");
  act(() => r.update(el("b", "three")));
  ({ layer } = parts(r));
  assert.equal(layer.props.testID, "cf-1");
  assert.equal(layer.props.tw.enter, "fade");
  // A contentKey wins over the text: the same key with a new text does not cross-fade.
  const t = render(cf({ contentKey: 1 }, "Morning"));
  act(() => t.update(cf({ contentKey: 1 }, "Evening")));
  assert.equal(parts(t).layer.props.testID, "cf-0");
  assert.equal(textOf(parts(t).layer), "Evening");
});

test("mounted in a later commit, it is drawn at rest", () => {
  const Host = ({ isShown }) => h("view", null, isShown ? cf({}, "Late") : null);
  const r = render(h(Host, { isShown: false }));
  act(() => r.update(h(Host, { isShown: true })));
  const layer = r.toJSON().children[0].children[0];
  assert.equal(layer.props.testID, "cf-0");
  assert.equal(layer.props.tw.enter, undefined);
});

test("every change cross-fades at once, also one during a cross-fade: the latest is the one arriving", () => {
  const r = render(cf({}, "A"));
  for (const t of ["B", "C", "D"]) {
    act(() => r.update(cf({}, t)));
  }
  const { box, layer } = parts(r);
  assert.equal(layer.props.testID, "cf-3", "a layer for each change, none held");
  assert.equal(layer.props.tw.enter, "fade");
  assert.equal(textOf(layer), "D");
  assert.equal(box.props["aria-label"], "D");
});

test("the props give the styles: duration, blur, alignment, size, a status when live", () => {
  const tw = (props) => parts(render(cf(props, "x")));
  assert.equal(tw({}).layer.props.tw.motion.d, 0.25);
  assert.equal(tw({ duration: 200 }).layer.props.tw.motion.d, 0.2);
  assert.equal(tw({ duration: 300 }).layer.props.tw.motion.d, 0.3);
  assert.equal(tw({}).layer.props.tw.blur_fade, "auto");
  assert.equal(tw({ blurFade: "none" }).layer.props.tw.blur_fade, "none");
  assert.equal(tw({ blurFade: 6 }).layer.props.tw.blur_fade, 6);
  for (const align of ["start", "center", "end"]) {
    assert.equal(tw({ align }).box.props.tw.justify, align);
  }
  assert.ok(tw({}).box.props.tw.motion, "the box's size on a spring by default");
  assert.equal(tw({ resize: "instant" }).box.props.tw.motion, undefined);
  assert.equal(tw({}).box.props.role, undefined);
  assert.equal(tw({ isLive: true }).box.props.role, "status");
  assert.equal(tw({ label: "Name" }).box.props["aria-label"], "Name");
});
