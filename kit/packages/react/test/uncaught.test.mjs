// An error that no boundary caught never leaves dev mode's window blank (src/reconciler.ts, "an
// error nothing caught"; T823): the app is mounted again once, then the error is shown until the
// next hot reload. A built app logs it and tells the native module, which ends an app with no window
// on screen (T306); a program that goes on after errors is not told of. The reconciler is compiled with esbuild and runs against
// a fake native host that keeps the texts of the tree it is given: no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useEffect } from "react";
import { until } from "./commits.mjs";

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

const batches = [];
const failures = [];
globalThis.__kitHost = {
  connect() {}, apply(json) { batches.push(JSON.parse(json)); }, request() { return "null"; }, dropBytes() {},
  appFailed(error, hasDrawn) { failures.push([error, hasDrawn]); },
};
const { render } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);

/** What the app under test does: its text, or an error in its render or in an effect. */
let act = () => "first";
let effect = () => {};
let mounts = 0;
const App = () => {
  useEffect(() => { mounts++; effect(); }, []);
  return h("text", null, act());
};
const fail = (message) => () => { throw new Error(message); };
/** A hot reload as dev mode makes it, with `apply` in the place of React's refresh. */
const reload = (apply = () => {}) => {
  const reloaded = globalThis.__kitWindow.mounted.reloading();
  apply();
  reloaded();
};
const last = () => JSON.stringify(batches.slice(-1));
const shows = (text) => until(() => last().includes(text), `the window to show ${JSON.stringify(text)}`);
const isDown = () => globalThis.__kitWindow.mounted.down;
/** Turns enough for anything that was going to happen by itself: each lets every timer due run. */
const turns = async () => { for (let i = 0; i < 100; i++) await new Promise((r) => setTimeout(r, 0)); };

test("a built app is taken down and is not mounted again", async () => {
  render(h(App));
  await shows("first");
  await until(() => mounts === 1, "the first mount");
  let renders = 0;
  act = () => { renders++; throw new Error("a built app's error"); };
  render(h(App));
  await until(() => renders > 0, "the render that throws");
  await turns();
  const tried = renders;
  await turns();
  assert.equal(renders, tried);
  assert.equal(mounts, 1);
  assert.equal(isDown(), "no");
  assert.ok(!last().includes("is not drawn"));
  // This host never says that a frame was shown.
  assert.deepEqual(failures, [["Error: a built app's error", false]]);
});

test("a program that goes on after errors is not ended for one of a render", async () => {
  globalThis.__kitGoesOnAfterErrors = true;
  act = () => "first";
  render(h(App));
  await shows("first");
  let renders = 0;
  act = () => { renders++; throw new Error("a part's error"); };
  render(h(App));
  await until(() => renders > 0, "the render that throws");
  await turns();
  assert.equal(failures.length, 1);
  globalThis.__kitGoesOnAfterErrors = false;
});

test("in dev mode, an error that a fresh mount does not have brings the app back at once", async () => {
  globalThis.__kitDevMode = true;
  act = () => "first again";
  const before = mounts;
  render(h(App));
  await until(() => mounts === before + 1, "the app mounted again");
  // The mounted component throws, as one does that kept its state under code with other hooks.
  const old = mounts;
  act = () => { if (mounts === old && !globalThis.__kitWindow.mounted.hasRetried) throw new Error("state of the code before"); return "drawn again"; };
  reload(() => render(h(App)));
  await shows("drawn again");
  await until(() => mounts === old + 1, "one more mount");
  assert.equal(isDown(), "no");
});

test("an error at every mount is shown, once, and new code draws the app", async () => {
  act = fail("a mistake in the new code");
  reload(() => render(h(App)));
  await shows("a mistake in the new code");
  assert.match(last(), /Save a file/);
  assert.equal(isDown(), "error");
  const sent = batches.length;
  await turns();
  assert.equal(batches.length, sent, "it is not mounted over and over");
  act = fail("another mistake");
  reload();
  await shows("another mistake");
  act = () => "repaired";
  reload();
  await shows("repaired");
  assert.equal(isDown(), "no");
});

test("an error in an effect is shown the same way", async () => {
  effect = fail("an effect's mistake");
  reload(() => globalThis.__kitWindow.mounted.remount("the test"));
  await shows("an effect's mistake");
  effect = () => {};
  act = () => "repaired again";
  reload();
  await shows("repaired again");
});
