// What a program started for a press is given (T511; src/launch.ts, launchEnvironment): one request
// each, answered by the event of the same number whatever the order, empty where the desktop gives
// no token or the request fails, and never a line of the log with the token in it. Against a fake
// native host, as early-close.test.mjs.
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

process.env.KIT_TRACE = "1"; // every event in the log, but for this one
let send;
let isRefusing = false;
const asked = [];
const said = [];
globalThis.__kitHost = {
  connect(cb) { send = cb; },
  apply() {},
  request(json) {
    const r = JSON.parse(json);
    if (r.op !== "activationToken") return "null";
    if (isRefusing) throw new Error("refused");
    asked.push(r.req);
    said.push(r.canOpenNothing);
    return "true";
  },
  dropBytes() {},
};
const lines = [];
for (const name of ["log", "error", "warn"]) console[name] = (...a) => lines.push(a.join(" "));
const write = process.stderr.write.bind(process.stderr);
process.stderr.write = (text, ...rest) => { lines.push(String(text)); return write(text, ...rest); };

const { render, launchEnvironment } = await import(pathToFileURL(join(dir, "react.mjs")).href);
render(h("view"));
await new Promise((r) => setImmediate(r));
const answer = (req, token) => send(JSON.stringify({ t: "activationtoken", req, environment: token ? { ONE: token, OTHER: token } : {} }));

test("each caller has the answer to its own request, whatever the order, with the names the desktop's side gives", async () => {
  const [first, second] = [launchEnvironment(), launchEnvironment()];
  const [a, b] = asked.splice(0);
  assert.notEqual(a, b);
  answer(b, "tok-b2");
  answer(a, "tok-a1");
  assert.deepEqual(await first, { ONE: "tok-a1", OTHER: "tok-a1" });
  assert.deepEqual(await second, { ONE: "tok-b2", OTHER: "tok-b2" });
});

test("no token, or a request that fails, gives nothing to pass on", async () => {
  const none = launchEnvironment();
  answer(asked.splice(0)[0]);
  assert.deepEqual(await none, {});
  isRefusing = true;
  assert.deepEqual(await launchEnvironment(), {});
  isRefusing = false;
});

test("a second answer, or one nobody asked for, is ignored", async () => {
  const once = launchEnvironment();
  const [req] = asked.splice(0);
  answer(req, "tok-c3");
  answer(req, "tok-d4");
  answer(9999, "tok-e5");
  assert.deepEqual(await once, { ONE: "tok-c3", OTHER: "tok-c3" });
});

test("a press that may open nothing says so, and no other", async () => {
  said.length = 0;
  const [maybe, sure] = [launchEnvironment({ canOpenNothing: true }), launchEnvironment()];
  asked.splice(0).forEach((req) => answer(req, "tok-f6"));
  await Promise.all([maybe, sure]);
  assert.deepEqual(said, [true, undefined]);
});

test("no line of the log holds a token", () => {
  assert.ok(!lines.some((l) => /tok-/.test(l)), lines.join("\n"));
});
