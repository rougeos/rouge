// A terminal element's text size reaches the core (docs/terminal.md, "Text size"; T2822): sent as
// `text_size`, not sent where there is none, and sent anew when it changes. Against a fake native host.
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

const batches = [];
globalThis.__kitHost = {
  connect() {},
  apply(batch) { batches.push(batch); },
  request: () => "null",
  dropBytes() {},
};
const { render } = await import(pathToFileURL(join(dir, "react.mjs")).href);
const drawn = async (element) => {
  batches.length = 0;
  render(element);
  await new Promise((r) => setTimeout(r, 50));
  return batches.join("");
};

test("a terminal's text size is sent, changed and left out", async () => {
  const none = await drawn(h("terminal", { source: "a" }));
  assert.match(none, /"source":"a"/);
  assert.doesNotMatch(none, /text_size/);
  assert.match(await drawn(h("terminal", { source: "a", textSize: 12 })), /"text_size":12\b/);
  assert.match(await drawn(h("terminal", { source: "a", textSize: 11.5 })), /"text_size":11\.5\b/);
  // A change is sent alone, so taking it away is said.
  assert.match(await drawn(h("terminal", { source: "a" })), /"text_size":null/);
});
