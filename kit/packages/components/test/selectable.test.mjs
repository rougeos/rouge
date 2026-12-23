// Whose Space it is in a focused list or table (src/selectable.ts, T102): type-select's while a
// name is being typed, the window's otherwise. The hook is compiled with esbuild and run under
// react-test-renderer, its keys given to it as the host does; the clock is the test's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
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
