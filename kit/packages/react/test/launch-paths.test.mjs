// The paths of an open as the app is given them (T663; src/launch.ts, readLaunch): text as a string,
// and one that is not UTF-8 as a Buffer of its bytes. Against a fake native host, as
// launch-environment.test.mjs.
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

let send;
globalThis.__kitHost = { connect(cb) { send = cb; }, apply() {}, request: () => "null", dropBytes() {} };
const { onLaunch, render } = await import(pathToFileURL(join(dir, "react.mjs")).href);
render(h("view"));
await new Promise((r) => setImmediate(r));

test("a path that is text is a string, and one that is not is its bytes, in their order", () => {
  const got = [];
  // One that waits for the first handler, and one that comes after.
  send(JSON.stringify({ t: "launch", kind: "open", paths: ["/a/\uFFFD.png", { bytes: "2f636166e9" }, "/b"] }));
  const stop = onLaunch((launch) => got.push(launch));
  send(JSON.stringify({ t: "launch", kind: "open", paths: ["/c"], isInNewWindow: true }));
  send(JSON.stringify({ t: "launch", kind: "activate" }));
  send(JSON.stringify({ t: "launch", kind: "activate", isByPress: true }));
  stop();
  assert.deepEqual(got, [
    { kind: "open", paths: ["/a/\uFFFD.png", Buffer.from([0x2f, 0x63, 0x61, 0x66, 0xe9]), "/b"] },
    { kind: "open", paths: ["/c"], isInNewWindow: true },
    { kind: "activate", isByPress: false },
    { kind: "activate", isByPress: true },
  ]);
  assert.ok(Buffer.isBuffer(got[0].paths[1]));
});
