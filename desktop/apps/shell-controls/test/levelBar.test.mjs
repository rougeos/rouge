// The level bar's motion (src/levelBar.tsx, T2763): a level set from elsewhere (a volume or
// brightness key) glides on the motion of a changed state; under the pointer, and when the system
// says back what a press asked for, it lands at once.
// The sources are compiled as an app is built and rendered with react-test-renderer: no native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";
import { styleCompilerEsbuild } from "../../../../kit/packages/style/src/plugins.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const app = fileURLToPath(new URL("..", import.meta.url));
const kit = join(app, "..", "..", "..", "kit");
// Inside the components' package (gitignored by node_modules), so `react` resolves.
mkdirSync(join(kit, "packages/components/node_modules"), { recursive: true });
const dir = mkdtempSync(join(kit, "packages/components/node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `export { LevelBar } from "./src/levelBar.tsx"; export { sunDim } from "@rouge-kit/icons";`,
    resolveDir: app,
    loader: "ts",
  },
  outfile: join(dir, "levelBar.mjs"),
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
const m = await import(pathToFileURL(join(dir, "levelBar.mjs")).href);

const bar = (value) => h(m.LevelBar, { label: "Volume", icon: m.sunDim, value, testID: "l", onChange: () => undefined });
const host = (tree, testID) => tree.root.findAll((n) => typeof n.type === "string" && n.props.testID === testID)[0];
const motion = (tree) => host(tree, "l-fill").props.tw.motion?.d ?? 0;

function rendered(value) {
  let tree;
  act(() => {
    tree = create(bar(value));
  });
  return tree;
}

const set = (tree, value) => act(() => tree.update(bar(value)));
/** A pointer event at a level, on a bar whose line is 100 pt. */
const track = (tree, phase, level) => act(() => host(tree, "l-track").props.onTrack({ phase, x: 42 + level * 100, w: 160, canceled: false }));

test("a level set from elsewhere glides", () => {
  const tree = rendered(0.3);
  set(tree, 0.6);
  assert.equal(motion(tree), 0.2);
});

test("under the pointer the level lands at once, also when the system says it late", () => {
  const tree = rendered(0.3);
  track(tree, "down", 0.8);
  assert.equal(motion(tree), 0);
  track(tree, "up", 0.8);
  set(tree, 0.8);
  assert.equal(motion(tree), 0, "what the press asked for");
  set(tree, 0.85);
  assert.equal(motion(tree), 0.2, "a key afterwards");
  set(tree, 0.8);
  assert.equal(motion(tree), 0.2, "and back to where the press was");
});

test("two fingers that turn back past an end move the level at once (T2900)", () => {
  const values = [];
  let tree;
  act(() => {
    tree = create(h(m.LevelBar, { label: "Volume", icon: m.sunDim, value: 0.5, testID: "l", onChange: (v) => values.push(v) }));
  });
  // A line of 100 pt.
  const swipe = (phase, dx) => act(() => host(tree, "l-track").props.onSwipe({ phase, dx, w: 160 }));
  swipe("down", 150);
  assert.equal(values.at(-1), 1);
  swipe("up", 140);
  assert.equal(values.at(-1), 0.9);
});
