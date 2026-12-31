// A change of language while the program runs (T2957): everything drawn is in the new language in one
// batch, also what a memoized part, a template or useMemo's caller holds, and the elements stay the
// same ones, so that what a person typed, chose and scrolled to stays. The reconciler and
// @rouge-kit/intl are compiled together, and run against a fake native host that keeps the tree as
// the batches leave it: no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, memo, useState } from "react";
import { until } from "./commits.mjs";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  stdin: {
    contents: 'export { render } from "./src/reconciler.ts"; export { TemplateList } from "./src/templateList.tsx"; export { msg, t, setLanguage, currentLanguage, formatDate } from "@rouge-kit/intl";',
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

// The catalogs beside the bundle, where the module looks for them.
mkdirSync(join(dir, "bundle.locales"));
const CATALOGS = { de: { hello: "Hallo", name: "Name", open: "Öffnen" }, ja: { hello: "こんにちは", name: "名前", open: "開く" } };
for (const [language, messages] of Object.entries(CATALOGS)) writeFileSync(join(dir, "bundle.locales", `${language}.json`), JSON.stringify({ language, isDeclared: true, messages }));

// The fake host: the props of each element as the batches leave them.
const nodes = new Map();
const batches = [];
const languageAsks = [];
globalThis.__kitHost = {
  connect() {},
  apply(json) {
    const batch = JSON.parse(json);
    batches.push(batch);
    for (const [op, id, a, b] of batch.ops ?? batch) {
      if (op === "c") nodes.set(id, { ...b });
      else if (op === "u") Object.assign(nodes.get(id), a);
      else if (op === "t") nodes.get(id).text = a;
    }
  },
  request(json) {
    const ask = JSON.parse(json);
    if (ask.op === "language") languageAsks.push(ask.tag);
    return "null";
  },
  dropBytes() {},
};
const { render, TemplateList, msg, t, setLanguage, formatDate } = await import(pathToFileURL(join(dir, "bundle.mjs")).href);

const said = () => [...nodes.values()].flatMap((n) => [n.text, n.label, n.placeholder, n.description, n.template && JSON.stringify(n.template)].filter(Boolean)).join(" | ");

let renders = 0;
let choose;
const Kept = memo(() => {
  renders++;
  const [chosen, set] = useState("first");
  choose = set;
  return h("view", null,
    h("text", null, t.string ? formatDate(new Date(Date.UTC(2026, 0, 15)), { month: "long" }, "UTC") : ""),
    h("text", null, String(msg("hello", "Hello"))),
    h("text", null, chosen),
    h("input", { placeholder: msg("name", "Name"), "aria-label": msg("name", "Name") }));
});
const Row = () => h("view", { "aria-label": msg("open", "Open") });
const ITEMS = [{ id: "a" }];
const App = () => h("view", null, h(Kept), h("text", null, msg("hello", "Hello")),
  h(TemplateList, { items: ITEMS, keyField: "id", rowHeight: 20, row: Row }));

test("every text follows the language in one batch, on the same elements", async () => {
  render(h(App));
  await until(() => batches.length > 0, "the first batch");
  choose("chosen by the person");
  await until(() => said().includes("chosen by the person"), "the choice");
  const ids = [...nodes.keys()];
  const before = said();
  assert.match(before, /January/);

  for (const [language, words] of [["de", ["Hallo", "Januar", "Name", "Öffnen"]], ["ja", ["こんにちは", "1月", "名前", "開く"]], ["en", ["Hello", "January", "Name", "Open"]]]) {
    const from = batches.length;
    setLanguage(language);
    await until(() => batches.length > from, `the batch in ${language}`);
    await new Promise((r) => setImmediate(r));
    assert.equal(batches.length - from, 1, `one batch for ${language}`);
    const now = said();
    for (const word of words) assert.ok(now.includes(word), `${language}: no ${word} in ${now}`);
    assert.deepEqual([...nodes.keys()], ids, "the same elements");
    assert.ok(now.includes("chosen by the person"), "the choice stays");
    assert.equal(languageAsks.at(-1), language);
  }
  assert.equal(said(), before, "back to English, nothing of another language is left");
});

test("two changes at once end in the last, with one batch", async () => {
  const from = batches.length;
  setLanguage("ja");
  setLanguage("de");
  await until(() => batches.length > from, "the batch");
  await new Promise((r) => setImmediate(r));
  assert.equal(batches.length - from, 1);
  assert.ok(said().includes("Hallo") && !said().includes("こんにちは"), said());
});

test("a language without a catalog leaves English, whole", async () => {
  const from = batches.length;
  setLanguage("fr");
  await until(() => batches.length > from, "the batch");
  assert.ok(said().includes("Hello") && !said().includes("Hallo"), said());
});
