// The keys of a focused list or table (src/selectable.ts, T102): whose Space it is (type-select's
// while a name is being typed, the window's otherwise), and which row the arrows start from when
// the app holds the selection. The hook is compiled with esbuild and run under
// react-test-renderer, its keys given to it as the host does; the clock is the test's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useState } from "react";
import { act, create } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const pkg = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { SELECTABLE_KEYS, useSelectable } from "./src/selectable.ts";
      export { addKeyListener } from "@rouge-kit/react";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "selectable.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "selectable.mjs")).href);

const NAMES = ["Budget", "My letter", "My report", "Myth"];
const ROWS = ["a", "b", "c", "d", "e"];

/** A list over NAMES: `type` gives it keys `ms` apart; `selected` is its row, `window` the keys that
 *  reached the window. */
function list(t) {
  t.mock.timers.enable({ apis: ["Date"], now: 10_000 });
  const seen = { selected: undefined, window: [] };
  const stop = m.addKeyListener((e) => seen.window.push(e.key));
  let s;
  const Probe = () => {
    s = m.useSelectable({
      order: NAMES, disabled: new Set(), text: (k) => k, rowHeight: 24, mode: "single",
      onSelectionChange: ([k]) => { seen.selected = k; },
    });
    return null;
  };
  let r;
  act(() => { r = create(h(Probe)); });
  t.after(() => { stop(); act(() => r.unmount()); });
  return {
    seen,
    wait: (ms) => t.mock.timers.tick(ms),
    type: (text, ms = 100) => {
      for (const key of text) {
        t.mock.timers.tick(ms);
        act(() => s.onKey({ key, shift: false, cmd: false, alt: false, ctrl: false }));
      }
    },
    arrow: () => act(() => s.onKey({ key: "ArrowDown", shift: false, cmd: false, alt: false, ctrl: false })),
    press: (k) => act(() => s.live.current(k, {})),
  };
}

test("a list claims Space, which the renderer drops otherwise", () => {
  assert.ok(m.SELECTABLE_KEYS.includes(" "));
});

test("Space with nothing being typed goes to the window, once a press", (t) => {
  const l = list(t);
  l.type("  ");
  assert.deepEqual(l.seen.window, [" ", " "]);
  assert.equal(l.seen.selected, undefined);
});

test("Space inside a name being typed is a part of it: \"my report\"", (t) => {
  const l = list(t);
  l.type("my r");
  assert.equal(l.seen.selected, "My report");
  assert.deepEqual(l.seen.window, []);
});

test("Space goes to the window once the typing's time is up, or an arrow or a press ended it", (t) => {
  const l = list(t);
  l.type("my");
  l.wait(1000);
  l.type(" ", 0);
  assert.deepEqual(l.seen.window, [" "]);
  l.type("my");
  l.arrow();
  l.type(" ");
  assert.equal(l.seen.window.length, 2);
  l.type("my");
  l.press("Budget");
  l.type(" ");
  assert.equal(l.seen.window.length, 3);
});

/** A list whose app holds the selection: `app` sets it as a button of the app's would, `answers`
 *  says whether the app takes what the list reports; `said` is what the list reported. */
function controlled(t, start, answers = true) {
  const said = [];
  let s;
  let set;
  const Probe = () => {
    const [selected, setSelected] = useState(start);
    set = setSelected;
    // A new array each render, as an app writes `selected={[id]}`.
    s = m.useSelectable({
      order: ROWS, disabled: new Set(), text: (k) => k, rowHeight: 24, mode: "multiple", selected: [...selected],
      onSelectionChange: (keys) => { said.push(keys.join("")); if (answers) setSelected(keys); },
    });
    return null;
  };
  let r;
  act(() => { r = create(h(Probe)); });
  t.after(() => act(() => r.unmount()));
  return {
    said,
    app: (keys) => act(() => set(keys)),
    key: (key, mods = {}) => act(() => s.onKey({ key, shift: false, cmd: false, alt: false, ctrl: false, ...mods })),
    press: (k, mods = {}) => act(() => s.live.current(k, mods)),
  };
}

test("the arrows start from the row the app selected before any press", (t) => {
  const down = controlled(t, ["c"]);
  down.key("ArrowDown");
  assert.deepEqual(down.said, ["d"]);
  const up = controlled(t, ["c"]);
  up.key("ArrowUp");
  assert.deepEqual(up.said, ["b"]);
});

test("the arrows go on from the row the app moved the selection to", (t) => {
  const l = controlled(t, ["a"]);
  l.press("b");
  l.app(["d"]);
  l.key("ArrowDown");
  l.app(["c"]);
  l.key("ArrowUp");
  l.app(["d"]);
  l.key("ArrowUp", { shift: true });
  assert.deepEqual(l.said, ["b", "e", "b", "cd"]);
});

test("the list's own moves keep their anchor and cursor when the app takes them", (t) => {
  const l = controlled(t, ["c"]);
  l.key("ArrowUp", { shift: true });
  l.key("ArrowUp", { shift: true });
  l.key("ArrowDown", { shift: true });
  assert.deepEqual(l.said, ["bc", "abc", "bc"]);
  // A row taken out of the selection is still where the arrows go on from.
  l.press("e", { cmd: true });
  l.press("e", { cmd: true });
  l.key("ArrowUp");
  assert.deepEqual(l.said.slice(3), ["bce", "bc", "d"]);
});

test("a fast second arrow goes on from the first, before the app has answered", (t) => {
  const l = controlled(t, ["a"], false);
  l.key("ArrowDown");
  l.key("ArrowDown");
  assert.deepEqual(l.said, ["b", "c"]);
});

test("a key the app gives twice counts once", (t) => {
  const l = controlled(t, ["a"]);
  l.app(["b", "b"]);
  l.key("ArrowDown");
  assert.deepEqual(l.said, ["c"]);
});

test("an app that answers late hears of a move back to the row it still shows", (t) => {
  const l = controlled(t, ["c"], false);
  l.key("ArrowDown");
  l.key("ArrowUp");
  assert.deepEqual(l.said, ["d", "c"]);
  l.app(["d"]);
  l.key("ArrowDown");
  assert.deepEqual(l.said, ["d", "c", "d"], "from c, where the keys had gone back to");
  l.app(["c"]);
  l.app(["d"]);
  l.key("ArrowDown");
  assert.equal(l.said.at(-1), "e");
});

test("an app that refuses a row hears of it at each press", (t) => {
  const l = controlled(t, ["a"], false);
  l.press("c");
  l.press("c");
  assert.deepEqual(l.said, ["c", "c"]);
});

/** A folder of files a to e, each row named by its file's name, with c selected by a press. `rename`
 *  gives c another name and place and selects it; `way` is what the app renders first. */
function renamed(t, name, way) {
  let s, setRows, setSelected, shown;
  const Probe = () => {
    const [rows, rowsTo] = useState(ROWS);
    const [selected, selectedTo] = useState([]);
    [setRows, setSelected, shown] = [rowsTo, selectedTo, selected];
    s = m.useSelectable({
      order: rows, disabled: new Set(), text: (k) => k, rowHeight: 24, mode: "multiple", selected, onSelectionChange: selectedTo,
    });
    return null;
  };
  let r;
  act(() => { r = create(h(Probe)); });
  t.after(() => act(() => r.unmount()));
  act(() => s.live.current("c", {}));
  const rows = () => setRows(ROWS.map((k) => (k === "c" ? name : k)).sort());
  const selection = () => setSelected([name]);
  const steps = { "in one render": [() => { rows(); selection(); }], "the rows first": [rows, selection], "the selection first": [selection, rows] }[way];
  for (const step of steps) act(step);
  return (key, mods = {}) => {
    act(() => s.onKey({ key, shift: false, cmd: false, alt: false, ctrl: false, ...mods }));
    return shown.join(" ");
  };
}

// [the new name, what Up selects, what Down selects, what Shift and Down select]
const RENAMES = {
  "moves down": ["dd", "d", "e", "dd e"],
  "moves up": ["aa", "a", "b", "aa b"],
  "becomes the first": ["0", "0", "a", "0 a"],
  "becomes the last": ["z", "e", "z", "z"],
};
for (const [what, [name, up, down, extended]] of Object.entries(RENAMES)) {
  test(`a file renamed ${what}: the arrows go to its new neighbors`, (t) => {
    for (const way of ["in one render", "the rows first", "the selection first"]) {
      assert.equal(renamed(t, name, way)("ArrowUp"), up, `Up, ${way}`);
      assert.equal(renamed(t, name, way)("ArrowDown"), down, `Down, ${way}`);
      assert.equal(renamed(t, name, way)("ArrowDown", { shift: true }), extended, `Shift and Down, ${way}`);
    }
  });
}
