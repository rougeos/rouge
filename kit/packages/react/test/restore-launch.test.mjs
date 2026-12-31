// The `restore` launch (T426; src/launch.ts) with the launches around it: it reaches the app as it was
// sent and in its place, its handler's answer is told to the backend once, and the person's close of the
// window the app started with does not drop it, as it is about other windows too. It is not answered for
// an app whose handler is not there yet, though the app has drawn.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url)), fileURLToPath(new URL("../src/launch.ts", import.meta.url))],
  outdir: dir,
  outExtension: { ".js": ".mjs" },
  // One copy of what they share, so that the backend's side and the test see the same launches.
  splitting: true,
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
let send;
const answered = [];
globalThis.__kitHost = { connect(cb) { send = cb; }, apply() {}, request: (said) => (answered.push(JSON.parse(said)), "null"), dropBytes() {} };
const { render } = await import(pathToFileURL(join(dir, "index.mjs")).href);
const { dropWaitingShows, onLaunch, runLaunch, waitingShows } = await import(pathToFileURL(join(dir, "launch.mjs")).href);

const restore = { kind: "restore", windows: ["front", "behind"] };
const activate = { kind: "activate", isByPress: false };
const action = { kind: "action", name: "new" };

test("restore waits for the first handler ahead of the rest, and a close before the first render leaves it", async () => {
  const got = [];
  const answers = [];
  runLaunch(restore, said => answers.push(said));
  runLaunch(activate);
  runLaunch(action);
  assert.equal(waitingShows(), 2);
  // The person closes the start's own window.
  assert.equal(dropWaitingShows(), 1);
  let draw;
  const stop = onLaunch(launch => {
    got.push(launch);
    if (launch.kind === "restore") return new Promise(resolve => { draw = resolve; });
  });
  assert.deepEqual(got, [restore, action]);
  // Not answered before the handler has.
  await new Promise(setImmediate);
  assert.deepEqual(answers, []);
  draw();
  await new Promise(setImmediate);
  assert.deepEqual(answers, [undefined]);
  stop();
});

test("an app that has drawn and takes its launches later has not answered restore before", async () => {
  const launched = () => answered.filter(said => said.op === "launched");
  let drawn = false;
  globalThis.__kitHost.apply = () => { drawn = true; };
  render(h("view"));
  for (let turn = 0; turn < 8 && !drawn; turn++) await new Promise(setImmediate);
  assert.ok(drawn);
  send(JSON.stringify({ t: "launch", ...restore, ask: 7 }));
  for (let turn = 0; turn < 8; turn++) await new Promise(setImmediate);
  assert.deepEqual(launched(), []);
  const stop = onLaunch(() => {});
  // The answer goes two turns later, once what the handler changed is drawn (reconciler.ts).
  for (let turn = 0; turn < 8 && !launched().length; turn++) await new Promise(setImmediate);
  assert.deepEqual(launched(), [{ op: "launched", ask: 7 }]);
  stop();
});
