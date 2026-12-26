// What React gives up leaves nothing behind (T736). React makes a component's elements while it
// renders, and may give that render up: a Suspense boundary that waits, a transition that is
// interrupted or replaced, an error that a boundary catches. It never tells the renderer. Elements
// were sent to the host as they were made, so each of those stayed, here and there, for good; an
// app that runs without a window then never had its collection at rest (release.test.mjs).
// The renderer is compiled with esbuild and runs against a fake native host that keeps count.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { Activity, Component, Suspense, createElement as h, startTransition, use, useState } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/reconciler.ts", import.meta.url))],
  outfile: join(dir, "reconciler.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

// The host's side: every element it was given and not told to remove, and every image's bytes.
const held = new Map([[0, { children: [] }]]);
const bytesHeld = new Set();
const remove = (id) => {
  for (const c of held.get(id).children) remove(c);
  held.delete(id);
};
let send;
globalThis.__kitHost = {
  connect(f) { send = f; },
  apply(json) {
    for (const [op, id, a, b] of JSON.parse(json).ops) {
      if (op === "c") held.set(id, { wire: { ...b }, children: [] });
      else if (op === "u") Object.assign(held.get(id).wire, a);
      else if (op === "t") held.get(id).wire.text = a;
      else if (op === "a" || op === "d") {
        const at = held.get(id).children;
        if (at.includes(a)) at.splice(at.indexOf(a), 1);
        if (op === "a") at.splice(b ? at.indexOf(b) : at.length, 0, a);
        else remove(a);
      }
    }
  },
  request() { return "null"; },
  putBytes(id) { bytesHeld.add(id); },
  dropBytes(id) { bytesHeld.delete(id); },
};
const { render, stats } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);

const shown = (id = 0) => {
  const n = held.get(id);
  return n.wire?.style?.hidden ? [] : [...(n.wire?.text ? [n.wire.text] : []), ...n.children.flatMap(shown)];
};
const until = async (is) => {
  const from = performance.now();
  while (!is()) {
    if (performance.now() - from > 30_000) throw new Error(`never came: ${is}; shown: ${shown().join(" ")}`);
    await new Promise((r) => setImmediate(r));
  }
};
const turns = async (n) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};
const reads = (s) => until(() => shown().join(" ") === s);

const bytes = () => Uint8Array.from([1, 2, 3]);
// Twenty rows and a picture, as a panel's: rendered before what makes React give up.
const Rows = () => h("view", null,
  Array.from({ length: 20 }, (_, i) => h("view", { key: i, id: `row-${i}` })), h("image", { image: { source: { bytes: bytes() } } }));

let show;
const App = () => {
  const [content, set] = useState(null);
  show = set;
  return h("view", null, h("text", null, "app"), content);
};
class Catches extends Component {
  state = { isCaught: false };
  static getDerivedStateFromError() { return { isCaught: true }; }
  render() { return this.state.isCaught ? h("text", null, "caught") : this.props.children; }
}

const Data = ({ of }) => h("text", null, use(of));
const Throws = () => { throw new Error("on purpose"); };
let interrupt;
let slowRenders = 0;
// The first time, a render longer than the 5 ms React goes on for before it lets others in: the
// person's press comes in between, and React starts the transition again after it.
const Interrupted = () => {
  slowRenders++;
  if (interrupt) {
    interrupt();
    interrupt = undefined;
    for (const from = performance.now(); performance.now() - from < 10; );
  }
  return h("text", null, "slow");
};
const Button = () => {
  const [, set] = useState(0);
  return h("view", { id: "button", onPress: () => set((n) => n + 1) });
};
const press = () => send(JSON.stringify({ t: "press", id: [...held].find(([, n]) => n.wire?.id === "button")[0] }));

const CASES = {
  "a boundary that waits at its first showing": async () => {
    show(h(Suspense, { fallback: h("text", null, "wait") }, h(Rows), h(Data, { of: new Promise(() => {}) })));
    await reads("app wait");
  },
  "a transition that waits, replaced by another": async () => {
    startTransition(() => show(h(Suspense, { key: "a" }, h(Rows), h(Data, { of: new Promise(() => {}) }))));
    startTransition(() => show(h("view", { key: "b" }, h(Rows), h(Data, { of: new Promise(() => {}) }))));
    await turns(20);
    show(h("text", null, "other"));
    await reads("app other");
  },
  "a transition interrupted by a press": async () => {
    slowRenders = 0;
    interrupt = () => setImmediate(press);
    startTransition(() => show(h("view", null, h(Rows), h(Interrupted), h("view", null, h(Rows)))));
    await reads("app slow");
    assert.equal(slowRenders, 2, "rendered, given up, and rendered again");
  },
  "an error that a boundary catches": async () => {
    show(h(Catches, null, h(Rows), h(Throws)));
    await reads("app caught");
  },
};

const quiet = console.error;
console.error = () => {}; // React's own report of the error thrown on purpose
render(h("view", null, h(App), h(Button)));
await reads("app");

/** What is held here and by the host, once React has given back what the last commit removed (in the
 *  turns after it) and a batch has followed: a picture's bytes go with the batch after its element. */
const count = async () => {
  await turns(100);
  show(h("text", null, "a batch"));
  await reads("app a batch");
  show(null);
  await reads("app");
  await turns(100);
  return { here: stats.nodes, there: held.size, bytes: bytesHeld.size };
};

for (const [name, once] of Object.entries(CASES)) {
  test(`${name}: nothing is left after 50`, async () => {
    const before = await count();
    for (let i = 0; i < 50; i++) {
      await once();
      show(null);
      await reads("app");
    }
    assert.deepEqual(await count(), before);
  });
}
// React hides what an `<Activity>` holds before it places what is around it. In a hidden one inside
// another, both come in one commit: the inner one's elements are hidden before they are placed.
test("what is hidden from the start is sent, hidden, and shown later", async () => {
  const before = await count();
  const content = (mode) => h("view", null, h(Activity, { mode },
    h("view", null, h(Activity, { mode }, h("view", null, h("text", null, "in a view")), "bare"))));
  show(content("hidden"));
  await until(() => held.size === before.there + 5);
  await reads("app");
  show(content("visible"));
  await reads("app in a view bare");
  show(null);
  await reads("app");
  assert.deepEqual(await count(), before);
});

process.on("exit", () => { console.error = quiet; });
