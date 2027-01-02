// Command-comma in a window without commands of its own, in an app that has settings (D578;
// src/reconciler.ts, hearKey; src/unfinishedWork.ts): from the key to the native module's call. The
// reconciler is compiled with esbuild and runs against a fake native host, as in quit-key.test.mjs.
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
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "react.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

Object.defineProperty(process, "platform", { value: "linux" });
process.env.XDG_CURRENT_DESKTOP = "Rouge";
process.env.KIT_HAS_SETTINGS = "1";
const calls = [];
const warnings = [];
let send;
let answer = "delivered";
let isCommandLogo = true;
const host = {
  connect(cb) { send = (e) => cb(JSON.stringify(e)); },
  apply() {},
  request: () => "null",
  dropBytes() {},
  isCommandLogo: () => isCommandLogo,
  OpenRequest: class {},
  openOwnSettings: async (row) => {
    calls.push(row);
    return [{ kind: answer }];
  },
};
globalThis.__kitHost = host;
const { addKeyListener, render } = await import(pathToFileURL(join(dir, "react.mjs")).href);

const settle = async () => {
  for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
};
render(h("view"));
await settle();
// (After the first drawing, which takes the console over.)
console.warn = (line) => warnings.push(line);

const COMMA = { t: "key", key: ",", cmd: true };
const press = async (key = COMMA) => {
  calls.length = 0;
  warnings.length = 0;
  send(key);
  await settle();
  return calls.length;
};

test("Command-comma that nothing took asks the desktop for the app's settings, once a press", async () => {
  assert.equal(await press(), 1);
  assert.deepEqual(calls, [""]);
  assert.deepEqual(warnings, []);
  for (const other of [{ cmd: false }, { shift: true }, { alt: true }, { repeat: true }, { key: "." }]) {
    assert.equal(await press({ ...COMMA, ...other }), 0, JSON.stringify(other));
  }
});

test("where Control is the shortcut key, no key asks for them", async () => {
  isCommandLogo = false;
  // (There the event says both.)
  assert.equal(await press({ ...COMMA, ctrl: true }), 0);
  isCommandLogo = true;
});

test("a listener that takes it keeps it, and an app without settings asks for nothing", async () => {
  const stop = addKeyListener(() => true);
  assert.equal(await press(), 0);
  stop();
  delete process.env.KIT_HAS_SETTINGS;
  assert.equal(await press(), 0);
  process.env.KIT_HAS_SETTINGS = "1";
});

test("a refusal, and a native module that has no such call, are each one line in the log", async () => {
  answer = "startFailed";
  assert.equal(await press(), 1);
  assert.deepEqual(warnings, ["kit: Settings was not opened: startFailed"]);
  delete host.openOwnSettings;
  assert.equal(await press(), 0);
  assert.deepEqual(warnings, ["kit: Settings was not opened: the native module is older than the app"]);
});
