// React's own ways to wait, in our renderer (T733): a transition, a deferred value, an action, a
// Suspense boundary whose data comes late, and one that suspends again. The first commit of a
// transition, and the one that shows a boundary's data, threw: "suspendOnActiveViewTransition is
// not a function", which ends an app.
// The renderer is compiled with esbuild and runs against a fake native host that keeps the tree the
// batches make. Each case runs in a process of its own, with React's development and production builds.
import { test } from "node:test";
import assert from "node:assert/strict";
import { fileURLToPath, pathToFileURL } from "node:url";
import {
  Activity, Fragment, Suspense, ViewTransition, createElement as h, startTransition, use, useActionState, useDeferredValue,
  useEffect, useLayoutEffect, useOptimistic, useState, useTransition,
} from "react";

const one = process.env.TRANSITIONS_CASE;

// ------------------------------------------------------------------ the fake host

// What a person would read, in order: the texts of the tree that no hidden element holds.
const tree = new Map([[0, { children: [] }]]);
const shown = (id = 0) => {
  const n = tree.get(id);
  return n.wire?.style?.hidden ? [] : [...(n.wire?.text ? [n.wire.text] : []), ...n.children.flatMap(shown)];
};
// Each different thing shown, a batch at a time.
const frames = [];
globalThis.__kitHost = {
  connect() {},
  apply(json) {
    for (const [op, id, a, b] of JSON.parse(json).ops) {
      if (op === "c") tree.set(id, { wire: { ...b }, children: [] });
      else if (op === "u") Object.assign(tree.get(id).wire, a);
      else if (op === "t") tree.get(id).wire.text = a;
      else if (op === "a" || op === "d") {
        const at = tree.get(id).children;
        if (at.includes(a)) at.splice(at.indexOf(a), 1);
        if (op === "a") at.splice(b ? at.indexOf(b) : at.length, 0, a);
      }
    }
    const now = shown().join(" ");
    if (now !== frames.at(-1)) frames.push(now);
  },
  request() { return "null"; },
  dropBytes() {},
};

const text = (s, id) => h("text", { id }, String(s));
/** Turns of the event loop until `is` holds: the event itself, not a time. */
const until = async (is) => {
  const from = performance.now();
  while (!is()) {
    if (performance.now() - from > 30_000) throw new Error(`never came: ${is}; shown so far: ${JSON.stringify(frames)}`);
    await new Promise((r) => setImmediate(r));
  }
};
const reads = (s) => until(() => frames.at(-1) === s);
/** A promise and its `come`, the data's arrival. */
const late = () => Promise.withResolvers();

// ------------------------------------------------------------------ the cases

let act;
const CASES = {
  async startTransition(render) {
    const App = () => {
      const [n, set] = useState(0);
      act = () => startTransition(() => set(n + 1));
      return text(n);
    };
    render(h(App));
    await reads("0");
    act();
    await reads("1");
    act();
    await reads("2");
  },

  async useTransition(render) {
    const data = late();
    const App = () => {
      const [value, set] = useState("old");
      const [isPending, start] = useTransition();
      act = () => start(async () => {
        const v = await data.promise;
        startTransition(() => set(v));
      });
      return h("view", {}, text(value), isPending ? text("pending") : null);
    };
    render(h(App));
    await reads("old");
    act();
    await reads("old pending");
    data.resolve("new");
    await reads("new");
  },

  async useDeferredValue(render) {
    const App = () => {
      const [value, set] = useState("a");
      const deferred = useDeferredValue(value);
      act = () => set("b");
      return h("view", {}, text(value), text(deferred));
    };
    render(h(App));
    await reads("a a");
    act();
    await reads("b b");
  },

  async "a Suspense boundary whose data comes late"(render) {
    const data = late();
    const Data = () => text(use(data.promise));
    render(h(Suspense, { fallback: text("loading") }, text("title"), h(Data)));
    await reads("loading");
    data.resolve("data");
    await reads("title data");
  },

  async "a boundary that suspends again: its content is hidden, then shown"(render) {
    const [first, second] = [late(), late()];
    const Data = ({ of }) => text(use(of));
    const App = () => {
      const [of, set] = useState(first.promise);
      act = () => set(second.promise);
      return h(Suspense, { fallback: text("loading") }, text("title", "title"), h(Data, { of }));
    };
    render(h(App));
    await reads("loading");
    first.resolve("one");
    await reads("title one");
    const title = () => tree.get(0).children.find((id) => tree.get(id).wire.id === "title");
    const kept = title();
    act();
    await reads("loading");
    second.resolve("two");
    await reads("title two");
    assert.equal(title(), kept, "the same element, not a new one");
  },

  async "a boundary that suspends again in a transition: its content stays"(render) {
    const [first, second] = [late(), late()];
    const Data = ({ of }) => text(use(of));
    const App = () => {
      const [of, set] = useState(first.promise);
      const [isPending, start] = useTransition();
      act = () => start(() => set(second.promise));
      return h("view", {}, h(Suspense, { fallback: text("loading") }, h(Data, { of })), isPending ? text("pending") : null);
    };
    render(h(App));
    await reads("loading");
    first.resolve("one");
    await reads("one");
    act();
    await reads("one pending");
    second.resolve("two");
    await reads("two");
  },

  async "useActionState and useOptimistic"(render) {
    const saved = late();
    const App = () => {
      const [name, save, isSaving] = useActionState(async (_was, next) => { await saved.promise; return next; }, "old");
      const [shownName, show] = useOptimistic(name);
      act = () => startTransition(() => { show("new?"); save("new"); });
      return h("view", {}, text(shownName), isSaving ? text("saving") : null);
    };
    render(h(App));
    await reads("old");
    act();
    await reads("new? saving");
    saved.resolve();
    await reads("new");
  },

  // Not animated here: its children are drawn, and each effect runs once a commit.
  async "ViewTransition draws its children"(render) {
    const ran = [];
    const ref = { current: null };
    const App = () => {
      const [n, set] = useState(0);
      act = () => startTransition(() => set(n + 1));
      useLayoutEffect(() => { ran.push(`layout ${n}`); });
      useEffect(() => { ran.push(`effect ${n}`); });
      return h("view", {}, h(ViewTransition, { ref, name: "page" }, text(`page ${n}`)), n % 2 ? h(ViewTransition, {}, text("odd")) : null);
    };
    render(h(App));
    await reads("page 0");
    act();
    await reads("page 1 odd");
    act();
    await reads("page 2");
    await until(() => ran.length === 6);
    assert.deepEqual(ran, ["layout 0", "effect 0", "layout 1", "effect 1", "layout 2", "effect 2"]);
    assert.equal(ref.current.name, "page");
  },

  async "Activity hides its children and shows them again"(render) {
    const App = () => {
      const [mode, set] = useState("visible");
      act = () => startTransition(() => set(mode === "visible" ? "hidden" : "visible"));
      return h("view", {}, text("kept"), h(Activity, { mode }, text("side")));
    };
    render(h(App));
    await reads("kept side");
    act();
    await reads("kept");
    act();
    await reads("kept side");
  },

  // Not supported, and said so: the app goes on.
  async "a ref on a Fragment stays null"(render) {
    const ref = { current: "untouched" };
    const App = () => {
      const [n, set] = useState(1);
      act = (to) => set(to);
      return h(Fragment, { ref }, Array.from({ length: n }, (_, i) => h("text", { key: i }, `row ${i}`)));
    };
    render(h(App));
    await reads("row 0");
    act(2);
    await reads("row 0 row 1");
    act(1);
    await reads("row 0");
    assert.equal(ref.current, null);
  },
};
// What was shown, in order, where the steps between matter: an old content that stays, or a
// fallback that must not come.
const FRAMES = {
  useDeferredValue: ["a a", "b a", "b b"],
  "a boundary that suspends again in a transition: its content stays": ["loading", "one", "one pending", "two"],
};
const SAYS = { "a ref on a Fragment stays null": /a ref on a <Fragment> is not supported/ };

// ------------------------------------------------------------------ the runs

if (one) {
  const { render } = await import(pathToFileURL(process.env.TRANSITIONS_BUNDLE).href);
  await CASES[one](render);
  if (FRAMES[one]) assert.deepEqual(frames, FRAMES[one]);
  process.stdout.write("done\n");
  process.exit(0);
} else {
  const { build } = await import("esbuild");
  const { mkdirSync, mkdtempSync, rmSync } = await import("node:fs");
  const { join } = await import("node:path");
  const { spawnSync } = await import("node:child_process");
  mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
  const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
  process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
  const bundle = join(dir, "reconciler.mjs");
  await build({
    entryPoints: [fileURLToPath(new URL("../src/reconciler.ts", import.meta.url))],
    outfile: bundle,
    bundle: true,
    platform: "node",
    format: "esm",
    external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
    logLevel: "error",
  });
  for (const kind of ["development", "production"]) {
    for (const name of Object.keys(CASES)) {
      test(`${name} (${kind})`, () => {
        const env = { ...process.env, NODE_ENV: kind, TRANSITIONS_CASE: name, TRANSITIONS_BUNDLE: bundle };
        const p = spawnSync(process.execPath, [fileURLToPath(import.meta.url)], { env, encoding: "utf8" });
        assert.equal(p.status, 0, p.stderr);
        assert.match(p.stdout, /done\n$/);
        if (SAYS[name]) assert.match(p.stdout + p.stderr, SAYS[name]);
      });
    }
  }
}
