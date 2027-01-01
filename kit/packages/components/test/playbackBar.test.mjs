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
  stdin: { contents: `export { PlaybackBar } from "./src/playbackBar.tsx";
export { native, Fakes, fake, useViewSize, useDisplayScale, useIsMotionReduced } from "@rouge-kit/react";`, resolveDir: pkg, loader: "ts" },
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
/** The bars a test rendered, taken away after it: a moving one would go on setting its steps. */
const mounted = [];
afterEach(() => {
  act(() => mounted.splice(0).forEach((tree) => tree.unmount()));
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
    label: "Position", itemKey: 1, position: 34, length: 96, canSeek: true, times: "left", testID: "p",
    onSeek: (s) => seen.asked.push(s), onHoldChange: (h) => seen.holds.push(h), ...props,
  };
  let tree;
  act(() => {
    tree = create(h(m.PlaybackBar, full));
  });
  mounted.push(tree);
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
  const t = rendered({ canSeek: false, times: undefined });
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
  let t;
  assert.ok(timers(() => (t = rendered({ position: { seconds: 34, at: 0, rate: 1 } }))) >= 3, "moving, it has one");
  t.unmount();
  assert.equal(timers(() => {}), 0);
});

// The fill's own movement: the line measured (192 pt at scale 1 unless said) and the values the bar
// sets read here; where they are drawn is test/playback_bar.py's.
function gliding(props, { width = 192, isReduced = false } = {}) {
  const set = [];
  m.native.setValue = (name, v) => set.push({ at: now, v });
  const full = { label: "Position", itemKey: 1, position: { seconds: 34, at: 0, rate: 1 }, length: 96, canSeek: true, times: "left", testID: "p", onSeek: () => {}, ...props };
  const fakes = [m.fake(m.useViewSize, () => ({ width, height: 6 })), m.fake(m.useDisplayScale, () => 1), m.fake(m.useIsMotionReduced, () => isReduced)];
  let commits = 0;
  const of = () => h(Profiler, { id: "bar", onRender: () => { commits += 1; } }, h(m.Fakes, { fakes }, h(m.PlaybackBar, full)));
  let tree;
  act(() => {
    tree = create(of());
  });
  mounted.push(tree);
  const hosts = (matches) => tree.root.findAll((n) => typeof n.type === "string" && matches(n.props));
  const played = () => hosts((p) => p.testID === "p-played")[0].props;
  return {
    set,
    played,
    commits: () => commits,
    /** The seconds the fill is drawn at, by its bound value or else its style. */
    at: () => (played().bind ? 1 + set.at(-1).v / width : 1 + parseFloat(played().style.abs[0]) / 100) * full.length,
    line: () => hosts((p) => p.role === "slider")[0],
    report: (position) => act(() => tree.update((Object.assign(full, { position }), of()))),
  };
}

test("moving, the fill takes a step when it has a pixel to go, and no render makes it", () => {
  const t = gliding({});
  const mountedIn = t.commits();
  pass(3000);
  // The words change at each second; a step renders nothing.
  assert.ok(t.commits() - mountedIn <= 4, `${t.commits() - mountedIn} renders in 3 s`);
  assert.ok(t.set.length >= 5 && t.set.length <= 7, `half a second a pixel: ${t.set.length} steps in 3 s`);
  const steps = t.set.slice(1).map((s, i) => [s.v - t.set[i].v, s.at - t.set[i].at]);
  assert.ok(steps.every(([v, ms]) => v === 1 && ms >= 480 && ms <= 530), JSON.stringify(steps));
  assert.ok(t.played().bind);
  // (The first bar would go on setting steps beside the film's.)
  act(() => mounted.splice(0).forEach((tree) => tree.unmount()));
  const film = gliding({ length: 7200 }, { width: 300 });
  pass(30000);
  assert.ok(film.set.length <= 2, `a two hour film: ${film.set.length} steps in 30 s`);
});

test("paused, with Reduce Motion, or with seconds alone, the fill has no steps", () => {
  for (const [props, how] of [[{ position: { seconds: 34, at: 0, rate: 0 } }, {}], [{ position: 34 }, {}], [{}, { isReduced: true }]]) {
    const t = gliding(props, how);
    pass(3000);
    assert.deepEqual(t.set, []);
    assert.equal(t.played().bind, undefined);
  }
});

test("a report that agrees, or is a little off, makes no jump; a far one is shown at once", () => {
  const t = gliding({});
  pass(3000);
  let before = t.at();
  t.report({ seconds: 37, at: 3000, rate: 1 });
  assert.ok(Math.abs(t.at() - before) <= 0.5, "agrees");
  pass(1000);
  before = t.at();
  t.report({ seconds: 37.2, at: 4000, rate: 1 });
  assert.ok(Math.abs(t.at() - before) <= 0.5, `0.8 s behind: ${before} to ${t.at()}`);
  const from = t.set.length;
  pass(2500);
  assert.ok(t.set.slice(from).every((s, i, all) => i === 0 || s.v - all[i - 1].v <= 1 && s.v >= all[i - 1].v), "taken up, never backwards");
  assert.ok(Math.abs(t.at() - 39.7) <= 0.5, `on the report again: ${t.at()}`);
  t.report({ seconds: 70, at: 6500, rate: 1 });
  assert.ok(Math.abs(t.at() - 70) <= 0.5, `a jump: ${t.at()}`);
});

test("a pause stops the fill where it is", () => {
  const t = gliding({});
  pass(3000);
  const before = t.at();
  // A second behind, as a player's last word can be: the fill does not go back to it.
  t.report({ seconds: 36, at: 3000, rate: 0 });
  assert.ok(Math.abs(t.at() - before) <= 0.5, `${before} to ${t.at()}`);
  const from = t.set.length;
  pass(3000);
  assert.equal(t.set.length, from);
  assert.equal(t.played().bind, undefined);
});

test("held, the fill is under the pointer with no easing", () => {
  const t = gliding({});
  pass(2000);
  act(() => t.line().props.onTrack({ phase: "down", x: 4 + 0.75 * 192, y: 10, w: 200, h: 22, canceled: false }));
  assert.equal(t.played().bind, undefined);
  assert.equal(t.played().style.abs[0], "-25%");
});

test("paused, then played: it moves at once from where it stood, before the player reports", () => {
  const t = gliding({});
  pass(3000);
  t.report({ seconds: 37, at: 3000, rate: 0 });
  pass(2000);
  const stood = t.at();
  t.report({ seconds: 37, at: now, rate: 1 });
  assert.ok(Math.abs(t.at() - stood) <= 0.5, `from where it stood: ${stood} to ${t.at()}`);
  const from = t.set.length;
  pass(1000);
  assert.ok(t.set.length - from >= 1 && t.at() - stood >= 0.5 && t.at() - stood <= 1.5, `${stood} to ${t.at()}`);
});

test("paused anywhere within a pixel, the fill never steps back, neither at the pause nor when it plays on", () => {
  // Half a second a pixel: ten places in one.
  for (let ms = 3000; ms < 3500; ms += 50) {
    const t = gliding({ position: { seconds: 34, at: now, rate: 1 } });
    pass(ms);
    const pixel = () => (t.at() / 96) * 192;
    const moving = pixel();
    t.report({ seconds: 34 + ms / 1000, at: now, rate: 0 });
    const stood = pixel();
    pass(200);
    t.report({ seconds: 34 + ms / 1000, at: now, rate: 1 });
    const taken = pixel();
    pass(100);
    const places = [moving, stood, taken, pixel()];
    assert.ok(places.every((p, i) => i === 0 || p >= places[i - 1] - 1e-6), `paused after ${ms} ms: ${places}`);
    // (Left mounted, it would go on setting steps beside the next one's.)
    act(() => mounted.splice(0).forEach((tree) => tree.unmount()));
  }
});

/** The times' texts: what each says, how wide the box around it is and may grow, and whether a
 *  screen reader is told to pass it by. */
const times = (tree) =>
  tree.root.findAll((n) => n.type === "text").map((n) => {
    let box = n.parent;
    while (box.type === undefined || typeof box.type !== "string" || box.props.style?.w === undefined) {
      box = box.parent;
    }
    return { words: n.props.children, w: box.props.style.w, max: box.props.style.max_w, isHidden: n.props["aria-hidden"] };
  });

/** A bar whose measured width is `width` (undefined: not laid out yet, the first frame). */
const sized = (props, width) => {
  const fakes = [m.fake(m.useViewSize, () => (width === undefined ? undefined : { width, height: 6 }))];
  let tree;
  act(() => {
    tree = create(h(m.Fakes, { fakes }, h(m.PlaybackBar, { label: "Position", itemKey: 1, position: 34, length: 96, canSeek: true, times: "total", testID: "p", onSeek: () => {}, ...props })));
  });
  mounted.push(tree);
  return tree;
};

test("the length after the line, hours, and each time's box from its words up to 40 pt", () => {
  const of = (props) => times(sized(props));
  const before = of({ position: 3599, length: 7260 }), after = of({ position: 3932, length: 7260 });
  assert.deepEqual(before.map((t) => t.words), ["59:59", "2:01:00"]);
  assert.deepEqual(after.map((t) => t.words), ["1:05:32", "2:01:00"]);
  assert.deepEqual(before.map((t) => [t.w, t.max]), after.map((t) => [t.w, t.max]), "the line does not shift over the hour");
  assert.deepEqual(of({}).map((t) => [t.words, t.w, t.max]), [["0:34", 30, 40], ["1:36", 30, 40]]);
  assert.equal(of({ times: "left" })[1].words, "\u22121:02");
  assert.deepEqual(of({ times: "left", isOnDarkGround: true }).map((t) => [t.w, t.max]), [[32, 32], [32, 32]]);
});

// The first frame is drawn before the bar knows its width: nothing that is drawn may depend on it.
// Which times show is the layout's (test/playback_bar.py).
test("what is drawn does not depend on the measured width", () => {
  const drawn = (width) => {
    const of = (n) => (typeof n === "string" ? n : {
      type: n.type,
      props: Object.fromEntries(Object.entries(n.props).filter(([k, v]) => k !== "aria-hidden" && k !== "children" && k !== "bind" && typeof v !== "function" && typeof v !== "object" || k === "style")),
      children: n.children?.map(of),
    });
    return of(sized({ position: 34, times: "left" }, width).toJSON());
  };
  for (const width of [300, 180, 140, 100]) {
    assert.deepEqual(drawn(width), drawn(undefined), `${width} pt`);
  }
});

test("a time the layout leaves out is not told to a screen reader", () => {
  // Words 30 pt each beside a 96 pt line: both from 30 + 30 + 16 + 96, the first from 30 + 8 + 96.
  for (const [width, want] of [[undefined, [false, false]], [172, [false, false]], [171, [false, true]], [134, [false, true]], [133, [true, true]]]) {
    assert.deepEqual(times(sized({}, width)).map((t) => t.isHidden), want, `${width} pt`);
  }
});

test("nothing is drawn at 0, the fill ends at the place from there on, and fills the line only at the end", () => {
  for (const [position, want] of [[0, "-100%"], [1, "-99.5%"], [100, "-50%"], [200, "0%"]]) {
    const t = gliding({ position, length: 200 });
    assert.equal(t.played().style.abs[0], want);
  }
});
