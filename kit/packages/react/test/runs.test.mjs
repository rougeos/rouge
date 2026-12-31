// The record of a run that crashed (node/runs.mjs, src/runs.ts; T2075): which ends the unit records,
// what it refuses to record, and that the windows noted are those the person has not closed. The same in
// a real user unit is crashed-run.units.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { build } from "esbuild";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { MOST_ID_BYTES, MOST_WINDOWS, readRecord, recordCrash, unitName, writeRecord } from "../node/runs.mjs";

const ID = "com.example.App";
const runtime = mkdtempSync(join(tmpdir(), "kit-runs-"));
const folder = `${runtime}/kit-runs/${ID}`;
process.on("exit", () => rmSync(runtime, { recursive: true, force: true }));
const run = () => readRecord(`${folder}/run.json`);
const crash = () => readRecord(`${folder}/crash.json`);
const clear = () => rmSync(folder, { recursive: true, force: true });

/** The end of run `was`, which had `windows`, as the manager tells its unit's stop. */
const ended = (result, status, was = "r1", windows = ["a"]) => {
  clear();
  writeRecord(folder, "run.json", was, windows);
  recordCrash({ XDG_RUNTIME_DIR: runtime, SERVICE_RESULT: result, EXIT_STATUS: status, INVOCATION_ID: "r1" }, ID);
  return crash();
};

test("a fault's signal is a crash, and nothing else is", () => {
  for (const status of ["SEGV", "ABRT", "BUS", "ILL", "FPE", "TRAP", "SYS"]) {
    assert.deepEqual(ended("core-dump", status), { run: "r1", windows: ["a"] }, status);
  }
  assert.deepEqual(ended("signal", "SEGV"), { run: "r1", windows: ["a"] });
  // Every other end that was seen of a user unit, and some that were not.
  for (const [result, status] of [
    ["signal", "KILL"], ["success", "TERM"], ["success", "0"], ["exit-code", "1"], ["exit-code", "101"], ["exit-code", "139"],
    ["oom-kill", "KILL"], ["oom-kill", "SEGV"], ["watchdog", "ABRT"], ["timeout", "KILL"], ["core-dump", "QUIT"], ["signal", "PIPE"], ["protocol", "0"],
    [undefined, "SEGV"],
  ]) assert.equal(ended(result, status), undefined, `${result} ${status}`);
});

test("only the run that ended, with a window, is recorded", () => {
  assert.equal(ended("core-dump", "SEGV", "r0"), undefined);
  assert.equal(ended("core-dump", "SEGV", "r1", []), undefined);
  clear();
  mkdirSync(folder, { recursive: true });
  writeFileSync(`${folder}/run.json`, '{"run":"r1","windows":["a"');
  recordCrash({ XDG_RUNTIME_DIR: runtime, SERVICE_RESULT: "core-dump", EXIT_STATUS: "SEGV", INVOCATION_ID: "r1" }, ID);
  assert.equal(crash(), undefined);
});

test("a later run without a window, or one that did not crash, leaves the earlier crash", () => {
  ended("core-dump", "SEGV");
  recordCrash({ XDG_RUNTIME_DIR: runtime, SERVICE_RESULT: "core-dump", EXIT_STATUS: "SEGV", INVOCATION_ID: "r2" }, ID);
  assert.deepEqual(crash(), { run: "r1", windows: ["a"] });
});

test("the record is the person's alone, and bounded", () => {
  clear();
  writeRecord(folder, "run.json", "r1", Array.from({ length: MOST_WINDOWS }, (_, i) => String(i)));
  assert.equal(statSync(`${folder}/run.json`).mode & 0o777, 0o600);
  assert.equal(run().windows.length, MOST_WINDOWS);
  writeRecord(folder, "run.json", "r1", Array.from({ length: MOST_WINDOWS + 1 }, (_, i) => String(i)));
  assert.equal(run(), undefined);
  writeRecord(folder, "run.json", "r1", ["é".repeat(MOST_ID_BYTES / 2)]);
  assert.equal(run().windows.length, 1);
  writeRecord(folder, "run.json", "r1", ["é".repeat(MOST_ID_BYTES / 2) + "a"]);
  assert.equal(existsSync(`${folder}/run.json`), false);
  // A write that fails leaves no older list behind.
  writeRecord(folder, "run.json", "r1", ["a"]);
  mkdirSync(`${folder}/run.json.new`);
  writeRecord(folder, "run.json", "r1", ["b"]);
  assert.equal(existsSync(`${folder}/run.json`), false);
});

test("an app's unit is named as the image names it", () => {
  assert.equal(unitName("com.rougeos.my-app"), "app-com.rougeos.my\\x2dapp.service");
});

// The app's side, against a fake native host: the run is put where runs.ts keeps it, as this process
// is in no unit.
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

let send;
const elements = new Map();
globalThis.__kitHost = {
  connect(cb) { send = cb; },
  apply(json) {
    // Each window's element, by the id it has: ["c", node, kind, props].
    for (const [op, node, , props] of JSON.parse(json).ops) if (op === "c" && props?.window?.id != null) elements.set(props.window.id, node);
  },
  request() { return "true"; },
  closingDone() {},
  dropBytes() {},
};
process.env.KIT_RUNS_WITHOUT_WINDOW = "1";
globalThis.__kitRun = { is: { folder, run: "r1", written: "[]", isClosing: false } };
const { crashedRun, currentRun, forgetCrash, forgetCrashedWindow, onClosing, render, Window } = await import(pathToFileURL(join(dir, "react.mjs")).href);
const within = { timeout: 10_000 };
/** Waits for what is to be, and gives up: a fault must fail the test, not keep it waiting. */
const until = async (done) => {
  for (const by = Date.now() + 5000; !done(); ) {
    assert.ok(Date.now() < by, `never true: ${done}`);
    await new Promise((r) => setImmediate(r));
  }
};
const seen = [];
const show = (...ids) => render(ids.map((id) => h(Window, { key: id, id, title: id, onClose: () => seen.push(["onClose", id, run()?.windows]) })));

test("one window leaves the offer, the others stay, and the last takes the record with it", () => {
  clear();
  assert.equal(forgetCrashedWindow("r0", "a"), true, "nothing is offered");
  writeRecord(folder, "crash.json", "r0", ["a", "b"]);
  assert.equal(forgetCrashedWindow("r0", "a"), true);
  assert.deepEqual(crashedRun(), { run: "r0", windows: ["b"] });
  assert.equal(forgetCrashedWindow("r0", "a"), true, "asked again");
  assert.deepEqual(crashedRun(), { run: "r0", windows: ["b"] });
  assert.equal(forgetCrashedWindow("r0", "b"), true);
  assert.equal(existsSync(`${folder}/crash.json`), false);
});

test("a later crash is not changed, and says whether it offers the window", () => {
  clear();
  writeRecord(folder, "crash.json", "r0b", ["a", "b"]);
  assert.equal(forgetCrashedWindow("r0", "a"), false);
  assert.equal(forgetCrashedWindow("r0", "c"), true);
  assert.deepEqual(crashedRun(), { run: "r0b", windows: ["a", "b"] });
});

test("a change that is refused never leaves the window offered as if it were gone", () => {
  clear();
  writeRecord(folder, "crash.json", "r0", ["a", "b"]);
  mkdirSync(`${folder}/crash.json.new`);
  assert.equal(forgetCrashedWindow("r0", "a"), true, "the whole record went");
  assert.equal(crashedRun(), undefined);
  if (process.getuid?.() !== 0) {
    clear();
    writeRecord(folder, "crash.json", "r0", ["a", "b"]);
    chmodSync(folder, 0o500);
    const said = forgetCrashedWindow("r0", "a");
    chmodSync(folder, 0o700);
    assert.equal(said, false);
    assert.deepEqual(crashedRun(), { run: "r0", windows: ["a", "b"] });
    // Neither changed nor removed, and the look afterwards fails.
    const read = fs.readFileSync;
    let looks = 0;
    fs.readFileSync = (file, ...rest) => {
      if (String(file).endsWith("/crash.json") && ++looks > 2) throw new Error("no descriptor left");
      return read(file, ...rest);
    };
    syncBuiltinESMExports();
    chmodSync(folder, 0o500);
    const unsure = forgetCrashedWindow("r0", "a");
    chmodSync(folder, 0o700);
    fs.readFileSync = read;
    syncBuiltinESMExports();
    assert.equal(looks, 3);
    assert.equal(unsure, false, "it may be there still");
  }
  writeFileSync(`${folder}/crash.json`, "{");
  assert.equal(forgetCrashedWindow("r0", "a"), false, "one that cannot be read");
});

test("the windows noted are those open, without the one closed before the app hears of it", within, async () => {
  clear();
  assert.equal(currentRun(), "r1");
  show("a", "b");
  await until(() => run()?.windows.length === 2 && elements.size === 2);
  send(JSON.stringify({ t: "windowclosed", root: elements.get("b") }));
  await until(() => seen.length === 1);
  assert.deepEqual(seen[0], ["onClose", "b", ["a"]]);
  // One held while the app is asked about its work.
  send(JSON.stringify({ t: "windowclosed", root: elements.get("a"), hold: "asked" }));
  await until(() => seen.length === 2);
  assert.deepEqual(seen[1], ["onClose", "a", undefined]);
});

test("a list that was refused is written at the next commit, though nothing has changed", within, async () => {
  clear();
  mkdirSync(`${folder}/run.json.new`, { recursive: true });
  show("e");
  await until(() => elements.has("e"));
  assert.equal(run(), undefined);
  rmSync(`${folder}/run.json.new`, { recursive: true });
  // Another commit, with the same ids.
  show("e");
  await until(() => run()?.windows.join() === "e");
  // Refused after one that was written: going back to that one writes it again.
  mkdirSync(`${folder}/run.json.new`);
  show("e", "f");
  await until(() => elements.has("f") && run() === undefined);
  rmSync(`${folder}/run.json.new`, { recursive: true });
  show("e");
  await until(() => run()?.windows.join() === "e");
  show();
  await until(() => run() === undefined);
});

test("a run that has begun to close notes nothing more", within, async () => {
  show("c");
  await until(() => run()?.windows.includes("c"));
  const atClosing = [];
  onClosing(() => atClosing.push(run()));
  send(JSON.stringify({ t: "closing", reason: "quit" }));
  await until(() => atClosing.length === 1);
  assert.deepEqual(atClosing, [undefined]);
  show("c", "d");
  for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
  assert.equal(run(), undefined);
});

test("a crash is read until it is forgotten, and only that one is", () => {
  clear();
  writeRecord(folder, "crash.json", "r0", ["a"]);
  assert.deepEqual(crashedRun(), { run: "r0", windows: ["a"] });
  forgetCrash("another");
  assert.deepEqual(crashedRun(), { run: "r0", windows: ["a"] });
  forgetCrash("r0");
  assert.equal(crashedRun(), undefined);
});
