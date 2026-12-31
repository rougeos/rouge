// What the playback bar (src/playbackBar.tsx, T2902) does with its timers and its events, on a clock
// made up here: when it advances itself and when it has no timer, what a release and a key ask, how
// long what was asked stays shown, and what ends a hold. The pointer, the keys and the screen
// reader themselves are test/playback_bar.py's.
// The sources are compiled as an app is built and rendered with react-test-renderer: no native host.
import { test, mock, beforeEach, afterEach } from "node:test";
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
// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: { contents: `export { PlaybackBar } from "./src/playbackBar.tsx";`, resolveDir: pkg, loader: "ts" },
  outfile: join(dir, "playbackBar.mjs"),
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
const m = await import(pathToFileURL(join(dir, "playbackBar.mjs")).href);

// performance.now() is this clock; setTimeout is node's mock.
let now = 0;
const real = performance.now;
beforeEach(() => {
  now = 0;
  performance.now = () => now;
  mock.timers.enable({ apis: ["setTimeout"] });
});
afterEach(() => {
  performance.now = real;
  mock.timers.reset();
});
/** Time passes, a few milliseconds at a time, so that each timer's answer can set the next. */
const pass = (ms) => {
  for (let t = 0; t < ms; t += 10) {
    now += 10;
    act(() => mock.timers.tick(10));
  }
};

function rendered(props) {
  const seen = { asked: [], holds: [] };
  const full = {
    label: "Position", itemKey: 1, position: 34, length: 96, canSeek: true, hasTimes: true, testID: "p",
    onSeek: (s) => seen.asked.push(s), onHoldChange: (h) => seen.holds.push(h), ...props,
  };
  let tree;
  act(() => {
    tree = create(h(m.PlaybackBar, full));
  });
  const hosts = (matches) => tree.root.findAll((n) => typeof n.type === "string" && matches(n.props));
  return {
    ...seen,
    said: () => String(hosts((p) => p.role === "group")[0]?.props["aria-label"]),
    line: () => hosts((p) => p.role === "slider")[0],
    bar: () => hosts((p) => p.role === "progressbar")[0],
    update: (more) => act(() => tree.update(h(m.PlaybackBar, Object.assign(full, more)))),
    unmount: () => act(() => tree.unmount()),
  };
}

/** A press event at `share` of a 408 pt press area: a 400 pt line. */
const track = (t, phase, share, canceled = false) => act(() => t.line().props.onTrack({ phase, x: 4 + share * 400, y: 10, w: 408, h: 22, canceled }));
const adjust = (t, e) => act(() => t.line().props.onAdjust(e));

test("both ends and three quarters, past the ends too", () => {
  for (const [share, want] of [[0, 0], [-0.1, 0], [0.75, 72], [1, 96], [1.3, 96]]) {
    const t = rendered({});
    track(t, "down", share);
    assert.deepEqual(t.asked, [], "nothing while held");
    track(t, "up", share);
    assert.deepEqual(t.asked, [want]);
    assert.deepEqual(t.holds, [true, false]);
  }
});

test("a canceled release asks nothing and gives the line back", () => {
  const t = rendered({});
  track(t, "down", 0.75);
  assert.equal(t.said(), "Position, 1:12 of 1:36");
  track(t, "up", 0.75, true);
  assert.deepEqual(t.asked, []);
  assert.equal(t.said(), "Position, 0:34 of 1:36");
});

test("what was asked stays shown until the player answers, a second at most", () => {
  const t = rendered({});
  track(t, "down", 0.75);
  track(t, "up", 0.75);
  pass(980);
  assert.equal(t.said(), "Position, 1:12 of 1:36");
  pass(40);
  assert.equal(t.said(), "Position, 0:34 of 1:36");
  track(t, "down", 0.75);
  track(t, "up", 0.75);
  t.update({ position: 71 });
  assert.equal(t.said(), "Position, 1:11 of 1:36", "the player's answer");
});

test("another item ends a hold, and nothing is asked", () => {
  const t = rendered({});
  track(t, "down", 0.75);
  t.update({ itemKey: 2, position: 0 });
  assert.equal(t.said(), "Position, 0:00 of 1:36");
  track(t, "move", 0.5);
  assert.equal(t.said(), "Position, 0:00 of 1:36");
  track(t, "up", 0.5);
  assert.deepEqual(t.asked, []);
});

test("a seek taken away, or the bar gone, lets go of a hold", () => {
  const taken = rendered({});
  track(taken, "down", 0.75);
  taken.update({ canSeek: false });
  assert.equal(taken.line(), undefined);
  assert.deepEqual(taken.holds, [true, false]);
  assert.equal(taken.said(), "Position, 0:34 of 1:36");
  const gone = rendered({});
  track(gone, "down", 0.75);
  gone.unmount();
  assert.deepEqual(gone.holds, [true, false]);
  assert.deepEqual(gone.asked, []);
});

test("a length not known: no press, no slider, the time played alone", () => {
  const t = rendered({ length: undefined });
  assert.equal(t.line(), undefined);
  assert.equal(t.said(), "Position, 0:34");
});

test("only shown, with no times, it is a progress bar that says its value", () => {
  const t = rendered({ canSeek: false, hasTimes: false });
  assert.equal(t.bar().props["aria-label"], "Position");
  assert.equal(t.bar().props.range.text, "0:34 of 1:36");
});

test("keys and set values: 5 s a step, the ends, clamped", () => {
  for (const [e, want] of [[{ step: 1 }, 39], [{ step: -1 }, 29], [{ step: 10 }, 84], [{ step: -10 }, 0], [{ limit: "min" }, 0], [{ limit: "max" }, 96], [{ value: 50 }, 50], [{ value: 500 }, 96]]) {
    const t = rendered({});
    adjust(t, e);
    assert.deepEqual(t.asked, [want], JSON.stringify(e));
  }
});

test("the keyboard reaches it unless it is told not to", () => {
  assert.equal(rendered({}).line().props.focusable, true);
  assert.equal(rendered({ isFocusable: false }).line().props.focusable, false);
});

test("a moving position is advanced at the turn of each second, and only then", () => {
  const t = rendered({ position: { seconds: 34.5, at: 0, rate: 1 } });
  pass(490);
  assert.equal(t.said(), "Position, 0:34 of 1:36");
  pass(20);
  assert.equal(t.said(), "Position, 0:35 of 1:36");
  pass(1000);
  assert.equal(t.said(), "Position, 0:36 of 1:36");
});

/** The timers set while `run` runs and time passes. */
function timers(run) {
  let count = 0;
  const set = globalThis.setTimeout;
  globalThis.setTimeout = (...a) => (count++, set(...a));
  try {
    run();
    pass(3000);
  } finally {
    globalThis.setTimeout = set;
  }
  return count;
}

test("no timer while paused, with a number of seconds, at the end, or once gone", () => {
  assert.equal(timers(() => rendered({ position: { seconds: 34, at: 0, rate: 0 } })), 0);
  assert.equal(timers(() => rendered({ position: 34 })), 0);
  assert.equal(timers(() => rendered({ position: { seconds: 96, at: 0, rate: 1 } })), 0);
  const moving = () => rendered({ position: { seconds: 34, at: 0, rate: 1 } });
  assert.ok(timers(moving) >= 3, "moving, it has one");
  const t = moving();
  t.unmount();
  assert.equal(timers(() => {}), 0);
});
