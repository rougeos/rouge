// The `restore` launch (T426; src/launch.ts) with the launches around it: it reaches the app as it was
// sent and in its place, its handler's answer is told to the backend once, and the person's close of the
// window the app started with does not drop it, as it is about other windows too.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/launch.ts", import.meta.url))],
  outfile: join(dir, "launch.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
const { dropWaitingShows, onLaunch, runLaunch, waitingShows } = await import(pathToFileURL(join(dir, "launch.mjs")).href);

const restore = { kind: "restore", windows: ["front", "behind"] };
const activate = { kind: "activate" };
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
