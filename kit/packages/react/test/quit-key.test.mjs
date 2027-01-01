// A Command-Q that nothing took asks the app to quit (T3030; src/reconciler.ts, hearKey): in an ordinary
// window on our desktop, and never in a piece of the desktop. The reconciler is compiled with esbuild and
// runs against a fake native host, as in window-controls.test.mjs.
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
const requests = [];
let send;
let isCommandLogo = true;
globalThis.__kitHost = {
  connect(cb) { send = (e) => cb(JSON.stringify(e)); },
  apply() {},
  request(json) {
    const r = JSON.parse(json);
    if (r.op === "quit") requests.push(r);
    return "null";
  },
  dropBytes() {},
  isCommandLogo: () => isCommandLogo,
};
const { addKeyListener, render, ShellSurface } = await import(pathToFileURL(join(dir, "react.mjs")).href);

render(h("view"));
for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));

const Q = { t: "key", key: "q", cmd: true };
/** How many quits this key asks for. */
const asks = (key = Q) => {
  requests.length = 0;
  send(key);
  return requests.length;
};

test("Command-Q that nothing took quits the app, as the person does", () => {
  assert.equal(asks(), 1);
  assert.deepEqual(requests, [{ op: "quit", asks: true }]);
  for (const other of [{ cmd: false }, { shift: true }, { alt: true }, { ctrl: true }, { repeat: true }, { key: "w" }]) {
    assert.equal(asks({ ...Q, ...other }), 0, JSON.stringify(other));
  }
  // Where Control is the shortcut key, the event says both.
  isCommandLogo = false;
  assert.equal(asks({ ...Q, ctrl: true }), 1);
  isCommandLogo = true;
});

test("a listener that took it, or says itself what it does, keeps it", () => {
  let stop = addKeyListener(() => true);
  assert.equal(asks(), 0);
  stop();
  stop = addKeyListener(() => false, undefined, true);
  assert.equal(asks(), 0);
  stop();
  stop = addKeyListener(() => false);
  assert.equal(asks(), 1);
  stop();
});

const settle = async (element) => {
  render(element);
  for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
};

test("never in a piece of the desktop, which draws shell surfaces, nor on another desktop", async () => {
  await settle(h(ShellSurface, { name: "bar", level: "top" }));
  assert.equal(asks(), 0);
  await settle(h("view"));
  assert.equal(asks(), 1);
  process.env.XDG_CURRENT_DESKTOP = "GNOME";
  assert.equal(asks(), 0);
  process.env.XDG_CURRENT_DESKTOP = "Rouge";
});
