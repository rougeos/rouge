// Rebuild at the end of an environment's page: what asks first and what goes on at once (T3155).
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { act, createElement as h } from "react";

const app = join(import.meta.dirname, "..");
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-environment-end-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "end.mjs");
await build({
  stdin: {
    contents: `export { EnvironmentEnd } from "./environmentEnd.tsx";
      export { whatStops } from "./environmentWords.ts";
      export { render, Window } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  plugins: [styleCompilerEsbuild({ css: join(app, "src/app.css") })],
});

// What is on screen: each element's id, text and parent, by its number.
const nodes = new Map();
const drop = id => {
  nodes.delete(id);
  for (const [child, { parent }] of nodes) if (parent === id) drop(child);
};
let send;
let nextDrawing = 0;
globalThis.__kitHost = {
  connect(listener) { send = event => listener(JSON.stringify(event)); },
  apply(batch) {
    for (const op of JSON.parse(batch).ops) {
      if (op[0] === "c") nodes.set(op[1], { name: op[3].id, text: op[3].text });
      if (op[0] === "u" && "text" in op[2]) nodes.get(op[1]).text = op[2].text;
      if (op[0] === "t") nodes.get(op[1]).text = op[2];
      if (op[0] === "a") nodes.get(op[2]).parent = op[1];
      if (op[0] === "d") drop(op[2]);
      if (op[0] === "fp") queueMicrotask(() => send({ t: "focusplace", ask: op[2] }));
    }
  },
  drawOwnSvg() { return { id: ++nextDrawing, release() {} }; },
  request() { return "null"; },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { EnvironmentEnd, whatStops, render, Window } = await import(pathToFileURL(bundle).href);

const find = name => [...nodes].findLast(([, one]) => one.name === `end-${name}`)?.[0];
const hit = name => act(async () => {
  const id = find(name);
  assert.ok(id !== undefined, name);
  send({ t: "press", id });
});
const says = words => [...nodes.values()].some(({ text }) => text?.includes(words));

const stopped = { id: "dev", name: "Development", color: "blue", image: "example/debian:13", folders: [], state: "stopped", sessions: [], ended: [], setup: { kind: "ready" } };
const running = { ...stopped, state: "running", sessions: [{ id: "one", name: "Shell", windows: 1 }] };

async function show(environment, work) {
  const calls = [];
  await act(async () => render(h(Window, null, h(EnvironmentEnd, {
    name: environment.name, hasFolders: false, work, ending: whatStops(environment, []), testID: "end",
    onRebuild: () => calls.push("rebuild"), onCancelRebuild: () => calls.push("cancel"), onRemove: () => calls.push("remove"),
  }))));
  return calls;
}
const failed = { kind: "rebuildFailed", reason: "diskFull" };

test("Try Again asks as Rebuild does while something runs", async () => {
  const calls = await show(running, failed);
  await hit("rebuild-button");
  assert.deepEqual(calls, []);
  assert.ok(says("Everything else installed in it is deleted."));
  assert.ok(says("Its open terminals will stop."));
  await hit("question-cancel");
  assert.deepEqual(calls, []);
  assert.equal(find("question-confirm"), undefined);
  await hit("rebuild-button");
  await hit("question-confirm");
  assert.deepEqual(calls, ["rebuild"]);
  assert.equal(find("question-confirm"), undefined);
});

test("Try Again goes on at once while nothing runs", async () => {
  const calls = await show(stopped, failed);
  await hit("rebuild-button");
  assert.deepEqual(calls, ["rebuild"]);
  assert.equal(find("question-confirm"), undefined);
});

test("Rebuild asks also while nothing runs, for what it deletes", async () => {
  const calls = await show(stopped, undefined);
  await hit("rebuild-button");
  assert.deepEqual(calls, []);
  assert.ok(!says("will stop"));
  await hit("question-confirm");
  assert.deepEqual(calls, ["rebuild"]);
});

test("a rebuild can be canceled until the new system takes the old one's place", async () => {
  for (const phase of ["downloading", "building"]) {
    const calls = await show(running, { kind: "rebuilding", phase });
    await hit("rebuild-cancel");
    assert.deepEqual(calls, ["cancel"]);
  }
  await show(running, { kind: "rebuilding", phase: "replacing" });
  assert.equal(find("rebuild-cancel"), undefined);
});
