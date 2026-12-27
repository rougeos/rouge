// Whether a text is drawn cut (T861; src/cutText.ts, native.cutText): one request each, answered by
// the event of the same number whatever the order, and nothing where no text is cut or the request
// fails. Against a fake native host, as launch-environment.test.mjs.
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
let isRefusing = false;
const asked = [];
globalThis.__kitHost = {
  connect(cb) { send = cb; },
  apply() {},
  request(json) {
    const r = JSON.parse(json);
    if (r.op !== "cutText") return "null";
    if (isRefusing) throw new Error("refused");
    asked.push(r);
    return "true";
  },
  dropBytes() {},
};
const { render, native } = await import(pathToFileURL(join(dir, "react.mjs")).href);
const node = { id: 7 }; // all a question takes of an element
render(h("view"));
await new Promise((r) => setImmediate(r));
const answer = (req, cut) => send(JSON.stringify({ t: "cuttext", req, ...cut }));

test("each question has the answer to its own request, whatever the order", async () => {
  const [first, second] = [native.cutText(node, [10, 20]), native.cutText(node, [10, 46])];
  const [a, b] = asked.splice(0);
  assert.deepEqual([a.id, a.at, b.at], [7, [10, 20], [10, 46]]);
  answer(b.req, {});
  answer(a.req, { text: "Notes rev 2.pdf", rect: [4, 12, 90, 18] });
  assert.deepEqual(await first, { text: "Notes rev 2.pdf", rect: [4, 12, 90, 18] });
  assert.equal(await second, undefined);
});

test("a request that fails answers that nothing is cut", async () => {
  isRefusing = true;
  assert.equal(await native.cutText(node, [1, 1]), undefined);
  isRefusing = false;
});
