// A kept app's window closed before its first render (T569; src/reconciler.ts, claimWindow): the
// events the backend held come at the thread's connection, in order, and the app's first
// `<Window>` is told of the close (its onClose, once) before any launch that came after the close
// reaches its onLaunch. The window is never asked for in between. The reconciler is compiled with
// esbuild and runs against a fake native host (`globalThis.__kitHost`): no window, no native
// module, as in forget.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { StrictMode, Suspense, createElement as h, use, useEffect, useLayoutEffect, useState } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "react.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

process.env.KIT_RUNS_WITHOUT_WINDOW = "1";
let send;
// What was asked of the window: true for each batch that opens one (it adds the first `window` element
// at the top of the tree), false for each request to close the one no element is in.
const asked = [];
const kinds = new Map();
const open = new Set();
globalThis.__kitHost = {
  connect(cb) { send = cb; },
  apply(json) {
    const wasOpen = open.size > 0;
    for (const [op, a, b] of JSON.parse(json).ops) {
      if (op === "c") kinds.set(a, b);
      if (op === "a" && a === 0 && kinds.get(b) === "window") open.add(b);
      if (op === "d" && a === 0) open.delete(b);
    }
    if (open.size > 0 && !wasOpen) asked.push(true);
  },
  request(json) {
    const r = JSON.parse(json);
    if (r.op === "window") asked.push(r.open);
    return "null";
  },
  dropBytes() {},
};
const { render, onLaunch, Window } = await import(pathToFileURL(join(dir, "react.mjs")).href);

const turns = async (n = 20) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};

// What happened, in order: "close" for onClose, a launch by its kind (or action's name).
const seen = [];
let shown = false;

// An effect that takes 10 ms: React's scheduler, which gives way after 5, then commits it in one
// turn of the event loop and what follows it in a later one.
const SlowEffect = () => {
  useEffect(() => {
    for (const from = performance.now(); performance.now() - from < 10; );
  }, []);
  return null;
};

// As the test app (components/test/app/lifetime.tsx): onLaunch registered in an effect; a launch
// shows the window but the action `echo`.
const App = () => {
  const [isOpen, setOpen] = useState(true);
  useEffect(
    () =>
      onLaunch((l) => {
        seen.push(l.kind === "action" ? l.name : l.kind);
        if (l.kind === "action" && l.name !== "show") return;
        setOpen(true);
      }),
    [],
  );
  shown = isOpen;
  if (!isOpen) return null;
  return h(Window, { onClose: () => { seen.push("close"); setOpen(false); } }, h("view", {}));
};

// An app that removes its `<Window>` in its first commit (a layout effect's update, rendered
// before the close can be told): the wait ends, and a launch after it is handled and shows it.
const Removed = () => {
  const [isGone, setGone] = useState(false);
  useLayoutEffect(() => setGone(true), []);
  useEffect(
    () =>
      onLaunch((l) => {
        seen.push(l.kind === "action" ? l.name : l.kind);
        setGone(false);
      }),
    [],
  );
  shown = !isGone;
  if (isGone) return null;
  return h(Window, { onClose: () => { seen.push("close"); setGone(true); } }, h("view", {}));
};

// An app that keeps its `<Window>` after the close, in a boundary that then waits for data: React
// runs the effects of what the boundary holds again when the data comes.
let waitFor;
let timesShown = 0;
const Kept = () => {
  const [data, setData] = useState(undefined);
  waitFor = setData;
  return h(Suspense, { fallback: null }, h(Window, { onClose: () => seen.push("close") }, h("view", {})), h(Reader, { data }));
};
const Reader = ({ data }) => {
  if (data) use(data);
  useLayoutEffect(() => { timesShown++; }, []);
  return null;
};

// As Files (apps/files/src/startFiles.tsx): onLaunch registered at the process's scope, just after
// its first render() and before React's first commit; a launch while its window is active is
// ignored; onClose renders null.
let active = false;
const filesOpen = () => {
  if (active) return;
  active = true;
  render(h(Window, { onClose: () => { seen.push("close"); active = false; render(null); } }, h("view", {})));
};
const filesHandler = (l) => {
  seen.push(l.kind === "action" ? l.name : l.kind);
  if (l.kind === "action" && l.name !== "show") return;
  filesOpen();
};

// One process, so one sequence a process: the queue and the window are the thread's.
const order = process.env.EARLY_CLOSE_ORDER;
const style = process.env.EARLY_CLOSE_STYLE;

if (!order) {
  // Each order in a process of its own (this file run again with EARLY_CLOSE_ORDER).
  const { spawnSync } = await import("node:child_process");
  const run = (o, st, env = {}) => {
    const p = spawnSync(process.execPath, [fileURLToPath(import.meta.url)], { env: { ...process.env, ...env, EARLY_CLOSE_ORDER: o, EARLY_CLOSE_STYLE: st }, encoding: "utf8" });
    return { status: p.status, out: p.stdout.trim().split("\n").pop(), err: p.stderr };
  };
  const cases = [
    // [what the backend held, in order; then what the app saw; whether it is shown; the window asked]
    ["activate,windowclosed", ["close"], false, []],
    ["activate,windowclosed,activate", ["close", "activate"], true, [true]],
    ["activate,windowclosed,action:echo", ["close", "echo"], false, []],
    ["activate,windowclosed,action:show", ["close", "show"], true, [true]],
  ];
  for (const [o, want, isShown, wantAsked] of cases) {
    test(`held ${o}, onLaunch in an effect`, () => {
      const r = run(o, "effect");
      assert.equal(r.status, 0, r.err);
      assert.deepEqual(JSON.parse(r.out), { seen: want, shown: isShown, asked: wantAsked });
    });
    // The handler is there before the close: it is given the start's own activate (which Files
    // ignores, its window being active), then the close, then what came after it.
    test(`held ${o}, onLaunch before the first commit (as Files)`, () => {
      const r = run(o, "files");
      assert.equal(r.status, 0, r.err);
      assert.deepEqual(JSON.parse(r.out), { seen: ["activate", ...want], shown: isShown, asked: wantAsked });
    });
    // Strict mode (development): the effects run twice at mount. The first claim tells the close,
    // and the second, of the same `<Window>`, is a closed one: told once, the window not asked for.
    // With a slow effect the second claim is still there when the batch is sent: before T731 it
    // asked for a window then, and on a busy machine without one.
    for (const [st, name] of [["strict", "under StrictMode"], ["strict-slow", "under StrictMode, with a slow effect"]]) {
      test(`held ${o}, ${name}`, () => {
        const r = run(o, st);
        assert.equal(r.status, 0, r.err);
        assert.deepEqual(JSON.parse(r.out), { seen: want, shown: isShown, asked: wantAsked });
      });
    }
  }
  // A visible start whose first commit has no `<Window>` (the app reads its data first): the start
  // window waits for the first `<Window>`, so nothing is asked of it before; a close made
  // meanwhile is told to that `<Window>`, which opens closed; a launch after the close shows it.
  for (const [o, want, isShown, wantAsked] of [
    ["", [], true, [true]],
    ["windowclosed", ["close"], false, []],
    ["windowclosed,activate", ["activate"], true, [true]],
  ]) {
    test(`a first commit of nothing, then ${o || "no close"}, then a <Window>`, () => {
      const r = run(o || "none", "null-first");
      assert.equal(r.status, 0, r.err);
      assert.deepEqual(JSON.parse(r.out), { seen: want, shown: isShown, asked: wantAsked });
    });
  }
  // An app that wants no window for a visible start says so with `<Window isShown={false}>`: the
  // start window is hidden once and not shown again, until a launch shows it.
  for (const [o, wantAsked] of [["none", [false]], ["activate", [false, true]]]) {
    test(`a visible start with <Window isShown={false}>, then ${o === "none" ? "nothing" : "an activate"}`, () => {
      const r = run(o, "hidden");
      assert.equal(r.status, 0, r.err);
      assert.deepEqual(JSON.parse(r.out).asked, wantAsked);
    });
  }
  // The same second claim with no strict mode, in an app as people have it: a window the person
  // closed stays closed when a boundary around it waits for data and shows its content again.
  for (const kind of ["development", "production"]) {
    test(`a closed <Window> the app keeps, in a boundary that waits again (${kind})`, () => {
      const r = run("windowclosed", "boundary", { NODE_ENV: kind });
      assert.equal(r.status, 0, r.err);
      assert.deepEqual(JSON.parse(r.out), { seen: ["close"], shown: 2, asked: [true] });
    });
  }
  // The `<Window>` that was to be told removed before it told: nobody is told (no `<Window>` is
  // left), the launches go on, and one that shows the app opens one window.
  test("held activate,windowclosed,activate, the <Window> removed before it told", () => {
    const r = run("activate,windowclosed,activate", "removed");
    assert.equal(r.status, 0, r.err);
    assert.deepEqual(JSON.parse(r.out), { seen: ["activate"], shown: true, asked: [true] });
  });
  test("held activate,windowclosed, the <Window> removed before it told", () => {
    const r = run("activate,windowclosed", "removed");
    assert.equal(r.status, 0, r.err);
    assert.deepEqual(JSON.parse(r.out), { seen: [], shown: false, asked: [] });
  });
} else {
  // The window the start opened is shown (KIT_WINDOWLESS unset). The held events come at the
  // connection, in the first render(), before its first commit (as T569's trace has them).
  if (style === "hidden") {
    const Hidden = () => {
      const [isShown, setShown] = useState(false);
      useEffect(() => onLaunch(() => setShown(true)), []);
      return h(Window, { isShown, onClose: () => seen.push("close") }, h("view", {}));
    };
    render(h(Hidden));
    await turns();
    if (order === "activate") send(JSON.stringify({ t: "launch", kind: "activate" }));
    await turns();
    process.stdout.write(JSON.stringify({ seen, shown, asked }) + "\n");
    process.exit(0);
  }
  if (style === "boundary") {
    render(h(Kept));
    await turns();
    send(JSON.stringify({ t: "windowclosed" }));
    await turns();
    waitFor(Promise.resolve());
    // The boundary's content back on screen: its effects have run a second time.
    for (const from = performance.now(); timesShown < 2 && performance.now() - from < 30_000; ) await turns(1);
    await turns();
    process.stdout.write(JSON.stringify({ seen, shown: timesShown, asked }) + "\n");
    process.exit(0);
  }
  if (style === "null-first") {
    render(null);
    await turns();
    for (const e of order === "none" ? [] : order.split(",")) {
      if (e === "windowclosed") send(JSON.stringify({ t: "windowclosed" }));
      else send(JSON.stringify({ t: "launch", kind: e }));
    }
    await turns();
    render(h(App));
    await turns();
    process.stdout.write(JSON.stringify({ seen, shown, asked }) + "\n");
    process.exit(0);
  }
  if (style === "files") {
    filesOpen();
    onLaunch(filesHandler);
  } else if (style === "strict") render(h(StrictMode, {}, h(App)));
  else if (style === "strict-slow") render(h(StrictMode, {}, h(App), h(SlowEffect)));
  else if (style === "removed") render(h(Removed));
  else render(h(App));
  for (const e of order.split(",")) {
    if (e === "windowclosed") send(JSON.stringify({ t: "windowclosed" }));
    else if (e.startsWith("action:")) send(JSON.stringify({ t: "launch", kind: "action", name: e.slice(7) }));
    else send(JSON.stringify({ t: "launch", kind: e }));
  }
  await turns();
  if (style === "files") shown = active;
  process.stdout.write(JSON.stringify({ seen, shown, asked }) + "\n");
  process.exit(0);
}
