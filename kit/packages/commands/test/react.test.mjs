// The throw on a conflict judges a settled registry, never the middle of a commit (D220;
// src/commandWindow.tsx, CommandRegistry.verify). Rendered with react-test-renderer through
// CommandWindow, CommandScope and useCommandHandler as an app writes them: a panel swapped for
// another in one commit, two handlers whose enabled states trade places in one commit (the new one
// first, as the order of effects can make it), a list re-keyed, a strict-mode double mount; none
// throws in development. Two panels that really conflict do throw in development, and only log
// in a release. The sources are compiled with esbuild and the style compiler, as an app is built;
// no native host (the window is not active, so it publishes nothing and hears no key).
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { Component, StrictMode, createElement as h } from "react";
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
    contents: `export * from "./src/index.ts";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "commands.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  // No define of NODE_ENV: the registry reads it at each check, so a test can run both kinds.
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "commands.mjs")).href);

const Back = m.command("go.back", { title: "Back" });
const KEYMAP = m.defineShortcuts([Back], { "go.back": "Mod+[" });

/** Catches what a render under it throws, as an app's or the canvas's boundary does. */
class Boundary extends Component {
  constructor(props) {
    super(props);
    this.state = { error: undefined };
  }

  static getDerivedStateFromError(error) {
    return { error };
  }

  componentDidCatch(error) {
    this.props.onError(error);
  }

  render() {
    return this.state.error ? null : this.props.children;
  }
}

/** A window over `children`, its registry's errors and what its boundary caught collected. */
function windowOf(children, { isStrict = false } = {}) {
  const errors = [];
  const caught = [];
  const registry = new m.CommandRegistry({ keymap: KEYMAP, platform: "mac", onError: (e) => errors.push(e) });
  const tree = (c) => h(Boundary, { onError: (e) => caught.push(e) }, h(m.CommandWindow, { registry, isActive: false }, c));
  const wrap = (c) => (isStrict ? h(StrictMode, null, tree(c)) : tree(c));
  let r;
  // React logs what a boundary caught; the test reads `caught` instead.
  const quiet = console.error;
  console.error = () => {};
  try {
    act(() => { r = create(wrap(children)); });
  } finally {
    console.error = quiet;
  }
  return {
    registry, errors, caught,
    update: (c) => {
      console.error = () => {};
      try {
        act(() => r.update(wrap(c)));
      } finally {
        console.error = quiet;
      }
    },
  };
}

const Handler = (props) => {
  m.useCommandHandler(Back, props.run, { isEnabled: props.isEnabled ?? true });
  return null;
};

const PanelA = () => h(Handler, { run: () => {} });
const PanelB = () => h(Handler, { run: () => {} });

test("a panel swapped for another in one commit does not throw", () => {
  const w = windowOf(h(PanelA, { key: "a" }));
  w.update(h(PanelB, { key: "b" }));
  w.update(h(PanelA, { key: "a" }));
  assert.deepEqual(w.caught, []);
  assert.deepEqual(w.errors, []);
  assert.equal(w.registry.stateOf(Back).isEnabled, true);
});

test("two handlers that trade their enabled state in one commit, the new one first, do not throw", () => {
  // The first in the tree updates first: it becomes enabled before the second becomes disabled,
  // so in the middle of the commit both are enabled in one scope.
  const pair = (isFirst) => [h(Handler, { key: "1", run: () => {}, isEnabled: !isFirst }), h(Handler, { key: "2", run: () => {}, isEnabled: isFirst })];
  const w = windowOf(pair(true));
  w.update(pair(false));
  w.update(pair(true));
  assert.deepEqual(w.caught, []);
  assert.deepEqual(w.errors, []);
});

test("a list re-keyed, each row a scope whose handler only the selected row enables, does not throw", () => {
  const Row = (props) => h(m.CommandScope, { name: `row-${props.id}`, isDisabled: !props.isSelected }, h(Handler, { run: () => {} }));
  const rows = (prefix, selected) => ["1", "2", "3"].map((id) => h(Row, { key: `${prefix}${id}`, id, isSelected: id === selected }));
  const w = windowOf(rows("a", "1"));
  w.update(rows("b", "2"));
  w.update(rows("c", "3"));
  assert.deepEqual(w.caught, []);
  assert.deepEqual(w.errors, []);
});

test("a strict-mode double mount in development does not throw", () => {
  const Panels = () => h(m.CommandScope, { name: "panel", isFocusScope: true }, h(Handler, { run: () => {} }));
  const w = windowOf([h(Panels, { key: "p" }), h(Handler, { key: "w", run: () => {} })], { isStrict: true });
  assert.deepEqual(w.caught, []);
  assert.deepEqual(w.errors, []);
});

test("two plain scopes that each enable the command at one depth throw in development, as the commit ends", () => {
  const Pane = (props) => h(m.CommandScope, { name: props.name }, h(Handler, { run: () => {} }));
  const w = windowOf([h(Pane, { key: "a", name: "a" })]);
  assert.deepEqual(w.caught, []);
  w.update([h(Pane, { key: "a", name: "a" }), h(Pane, { key: "b", name: "b" })]);
  assert.equal(w.caught.length, 1);
  assert.match(String(w.caught[0].message), /go\.back has 2 enabled handlers at the same depth: a \(depth 1\), b \(depth 1\)/);
  assert.equal(w.errors.filter((e) => e.kind === "conflict").length, 1, "in the errors as well");
});

test("two panels, each a focus scope, are not a conflict; the same conflict in a release is logged once and nothing throws", () => {
  const Panel = (props) => h(m.CommandScope, { name: props.name, isFocusScope: true }, h(Handler, { run: () => {} }));
  const w = windowOf([h(Panel, { key: "a", name: "a" }), h(Panel, { key: "b", name: "b" })]);
  assert.deepEqual(w.caught, []);
  const was = process.env.NODE_ENV;
  process.env.NODE_ENV = "production";
  try {
    const Pane = (props) => h(m.CommandScope, { name: props.name }, h(Handler, { run: () => {} }));
    const r = windowOf([h(Pane, { key: "a", name: "a" }), h(Pane, { key: "b", name: "b" })]);
    r.update([h(Pane, { key: "a", name: "a" }), h(Pane, { key: "b", name: "b" }), h(Handler, { key: "x", run: () => {}, isEnabled: false })]);
    assert.deepEqual(r.caught, []);
    assert.equal(r.errors.filter((e) => e.kind === "conflict").length, 1);
    assert.equal(r.registry.stateOf(Back).isEnabled, false);
  } finally {
    if (was === undefined) {
      delete process.env.NODE_ENV;
    } else {
      process.env.NODE_ENV = was;
    }
  }
});
