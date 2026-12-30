// The slider's motion (src/slider.tsx, T2763): a value changed by the app glides there on the
// library's motion for a changed state, knob and fill alike; while the pointer holds the knob, and
// in the commit of its release, nothing of it moves by itself. Which elements carry the motion is
// read here; where each frame draws them is behaviour.py's (`follow-slider.glide`).
// The sources are compiled as an app is built and rendered with react-test-renderer: no native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, Profiler } from "react";
import { act, create } from "react-test-renderer";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const pkg = fileURLToPath(new URL("..", import.meta.url));
// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: { contents: `export { Slider } from "./src/slider.tsx";`, resolveDir: pkg, loader: "ts" },
  outfile: join(dir, "slider.mjs"),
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
const m = await import(pathToFileURL(join(dir, "slider.mjs")).href);

const hosts = (tree, matches) => tree.root.findAll((n) => typeof n.type === "string" && matches(n.props));
const knob = (tree) => hosts(tree, (p) => p.testID === "s-knob")[0];
/** The part of the fill that is as wide as the value. */
const fill = (tree, share) => hosts(tree, (p) => p.style?.w === `${share * 100}%`)[0];
/** The duration of the motion that the knob and the fill carry: the same for both. */
function motion(tree, share) {
  const [a, b] = [knob(tree).props.tw.motion, fill(tree, share).props.tw.motion];
  assert.deepEqual(a, b, "the knob and the fill move alike");
  return a?.d ?? 0;
}

function rendered(props) {
  let tree;
  act(() => {
    tree = create(h(m.Slider, { label: "Volume", testID: "s", ...props }));
  });
  return tree;
}

const drag = (tree, phase, x, isCanceled = false) =>
  act(() => knob(tree).props.onDrag({ phase, placed: [x, 0], room: [200, 0], isCanceled }));

test("at rest the knob and the fill carry the motion of a changed state", () => {
  const tree = rendered({ value: 0.3 });
  assert.equal(motion(tree, 0.3), 0.2);
  act(() => tree.update(h(m.Slider, { label: "Volume", testID: "s", value: 0.6 })));
  assert.equal(motion(tree, 0.6), 0.2);
  assert.equal(knob(tree).props.range.v, 0.6, "the value said is the new one at once");
});

test("held by the pointer, and as it is let go, nothing moves by itself", () => {
  const said = [], commits = [];
  let tree;
  act(() => {
    // Read at each commit: the release's own comes before the one that gives the motion back.
    const onRender = () => tree && commits.push([knob(tree).props.range.v, knob(tree).props.tw.motion?.d ?? 0]);
    tree = create(h(Profiler, { id: "s", onRender },
      h(m.Slider, { label: "Volume", testID: "s", defaultValue: 0.5, onChange: (v) => said.push(v) })));
  });
  drag(tree, "down", 100);
  assert.equal(motion(tree, 0.5), 0, "at the press");
  drag(tree, "move", 160);
  assert.equal(motion(tree, 0.8), 0, "while dragged");
  assert.deepEqual(said, [0.8]);
  commits.length = 0;
  drag(tree, "up", 40);
  assert.deepEqual(commits, [[0.2, 0], [0.2, 0.2]], "the release lands, and the motion is given back after it");
});

test("a press on the track jumps", () => {
  const tree = rendered({ defaultValue: 0.5 });
  drag(tree, "down", 20);
  assert.equal(motion(tree, 0.1), 0);
});
