// The battery's copy (src/useBattery.ts) over the system package's real family, with a helper whose
// words the test writes: what a reader sees before the first value, with one, with a charge not said,
// with no battery, with no service and after the helper has ended. The source is compiled with esbuild
// first.
import { after, mock, test } from "node:test";
import assert from "node:assert/strict";
import childProcess from "node:child_process";
import { EventEmitter } from "node:events";
import { PassThrough } from "node:stream";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";
import { act, create } from "react-test-renderer";
import { createElement as h } from "react";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

// Any file will do for the helper that is never started: the start is the test's.
process.env.KIT_SYSTEM_HELPER = fileURLToPath(import.meta.url);
const stdin = new PassThrough();
const stdout = new PassThrough();
const helper = Object.assign(new EventEmitter(), { stdin, stdout, pid: 1 });

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  stdin: {
    contents: 'export { useBattery } from "./src/useBattery.ts"; export { getDb } from "@rouge-kit/live-query";',
    resolveDir: fileURLToPath(new URL("..", import.meta.url)),
    loader: "ts",
  },
  outfile: join(dir, "battery.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "battery.mjs")).href);
// From here on: the compiler starts a program of its own.
mock.method(childProcess, "spawn", () => helper);

let drawn;
after(() => {
  act(() => drawn?.unmount());
  rmSync(dir, { recursive: true, force: true });
  // The writer follows the value for as long as the program runs.
  setImmediate(() => process.exit());
});

test("a reader sees the service's battery, and none where there is none to show", async () => {
  let seen;
  const Reader = () => {
    seen = m.useBattery().battery;
    return null;
  };
  act(() => {
    drawn = create(h(Reader));
  });
  const send = async data => {
    await act(async () => {
      stdout.write(JSON.stringify(data) + "\n");
      await sleep(20);
    });
  };
  const say = (state, value) => send({ source: "power.battery", state, value });
  const full = { isPresent: true, percentage: 57, state: "discharging", timeToEmpty: 5400, timeToFull: null, health: 90, chargeCycles: 10, warning: "none" };
  const known = { percentage: 57, state: "discharging", timeToEmpty: 5400, timeToFull: undefined };
  assert.equal(seen, undefined);
  await send({ protocol: 1, family: "power" });
  await say("value", full);
  assert.deepEqual(seen, known);
  for (const [name, state, value] of [
    ["a charge not said", "value", { ...full, percentage: null }],
    ["no battery", "value", { isPresent: false, percentage: null }],
    ["no power service", "noService"],
    ["not known", "unknown"],
  ]) {
    await say(state, value);
    assert.equal(seen, undefined, name);
    await say("value", full);
    assert.deepEqual(seen, known, `back after ${name}`);
  }
  await say("value", { ...full, state: "charging", percentage: 58, timeToEmpty: null, timeToFull: 600 });
  assert.deepEqual(seen, { percentage: 58, state: "charging", timeToEmpty: undefined, timeToFull: 600 });
  // The helper ends: what it said last is not shown any more.
  await act(async () => {
    helper.emit("exit", 3, null);
    helper.emit("close", 3, null);
    await sleep(20);
  });
  assert.equal(seen, undefined);
  assert.equal(m.getDb().raw.all("SELECT * FROM battery").length, 1);
});
