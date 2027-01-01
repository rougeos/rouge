// The app's language reaches the text engine (src/reconciler.ts, `render`; D217, T371): the
// renderer sends it to the native host before the first commit, and again when it changes. The
// reconciler and @rouge-kit/intl are compiled together with esbuild, so that the test changes the
// same language the reconciler reads, and run against a fake native host
// (`globalThis.__kitHost`) that keeps each request and batch: no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { until } from "./commits.mjs";

// Inside the package (gitignored by node_modules), so `react` resolves from the workspace's
// node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  stdin: {
    contents: 'export { render } from "./src/reconciler.ts"; export { setLanguage } from "@rouge-kit/intl";',
    resolveDir: fileURLToPath(new URL("..", import.meta.url)),
    loader: "ts",
  },
  outfile: join(dir, "bundle.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

// The fake host: what it is asked, in order.
const calls = [];
globalThis.__kitHost = {
  connect() {},
  apply() { calls.push({ batch: true }); },
  request(json) { calls.push(JSON.parse(json)); return "null"; },
  dropBytes() {},
};
const { render, setLanguage } = await import(pathToFileURL(join(dir, "bundle.mjs")).href);

const languages = () => calls.filter((c) => c.op === "language").map((c) => c.tag);

test("the language is sent before the first commit, and again when it changes", async () => {
  render(h("view", null));
  await until(() => calls.some((c) => c.batch), "the first batch");
  const first = calls.findIndex((c) => c.op === "language");
  const batch = calls.findIndex((c) => c.batch);
  assert.ok(first >= 0, "no language was sent");
  assert.ok(first < batch, "the first commit came before the language");
  assert.deepEqual(languages(), ["en"]);

  assert.deepEqual(calls[first].words, { cut: "Cut", copy: "Copy", paste: "Paste", learnSpelling: "Learn Spelling", noGuesses: "No Guesses Found" });

  // The pseudo-language is English to the text engine. The words are in the language they are sent with.
  setLanguage("pseudo-long");
  await until(() => languages().length === 2, "the language again");
  assert.deepEqual(languages(), ["en", "en"]);
  const { cut } = calls.filter((c) => c.op === "language").at(-1).words;
  assert.ok(cut !== "Cut" && cut.startsWith("⟦"), cut);
  // The same language again changes nothing.
  setLanguage("pseudo-long");
  await new Promise((r) => setImmediate(r));
  assert.deepEqual(languages(), ["en", "en"]);
  setLanguage("en");
});
