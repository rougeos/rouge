// The framed list (src/list.tsx, `variant="framed"`; T2834): its arithmetic (src/list-framed.ts), and
// the records it sends, rendered with the reconciler against a fake native host, as
// list-records.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, Fragment, useEffect } from "react";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

const pkg = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { List } from "./src/list.tsx";
      export * from "./src/list-framed.ts";
      export { render } from "@rouge-kit/react";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "framed.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});

const batches = [];
let event;
globalThis.__kitHost = {
  connect(listener) { event = (e) => listener(JSON.stringify(e)); },
  apply(batch) { batches.push(JSON.parse(batch)); },
  request() { return "null"; },
  dropBytes() {},
};
const { List, render, framedTops, framedHeight, framedFaults, sectionItems } = await import(pathToFileURL(join(dir, "framed.mjs")).href);

const items = (from, count) => Array.from({ length: count }, (_, i) => ({ id: `i${from + i}`, title: `App ${from + i}` }));
const section = (id, list, title = id) => ({ id, title, items: list });
const heightOf = (sections) => framedHeight(framedTops(sections));

test("the frame is as high as its rows, with 4 pt at both ends", () => {
  assert.equal(heightOf([section("s", items(0, 1))]), 4 + 28 + 36 + 4);
  assert.equal(heightOf([section("s", items(0, 2)), section("o", items(2, 3))]), 4 + 28 + 72 + 28 + 108 + 4);
  assert.equal(heightOf([section("", items(0, 3), "")]), 4 + 108 + 4);
});

test("with more than fits, the last row is cut through its middle, at 268 pt at the most", () => {
  // Under a heading the rows' middles stand at 50, 86, ... 266.
  assert.equal(heightOf([section("s", items(0, 150))]), 266);
  assert.equal(heightOf([section("s", items(0, 3)), section("o", items(3, 20))]), 4 + 28 + 108 + 28 + 72 + 18);
});

test("a section with no items draws no heading, and with no items at all the frame is its most", () => {
  assert.deepEqual(framedTops([section("s", []), section("o", items(0, 2))]), [28, 64, 100]);
  assert.equal(heightOf([section("s", [])]), 268);
  assert.equal(heightOf([]), 268);
});

test("where each row begins skips the headings", () => {
  assert.deepEqual(framedTops([section("s", items(0, 2)), section("o", items(2, 2))]), [28, 64, 128, 164, 200]);
});

test("the items of the same sections are the same list", () => {
  const sections = [section("s", items(0, 2)), section("o", items(2, 1))];
  assert.equal(sectionItems(sections), sectionItems(sections));
  assert.deepEqual(sectionItems(sections).map((i) => i.id), ["i0", "i1", "i2"]);
});

test("one id in two sections, and spoken words without the title, are faults", () => {
  assert.deepEqual(framedFaults([section("s", items(0, 2)), section("o", items(2, 2))]), []);
  assert.equal(framedFaults([section("s", items(0, 2)), section("o", items(1, 1))]).length, 1);
  assert.equal(framedFaults([section("s", [{ id: "a", title: "Notes", spoken: "Your default" }])]).length, 1);
  assert.equal(framedFaults([section("s", [{ id: "a", title: "Notes", spoken: "Notes, Your default" }])]).length, 0);
});

const Rendered = ({ tell }) => { useEffect(tell); return null; };
let lists = 0;
/** As list-records.test.mjs: each call renders a list and gives the records it sends. */
const list = () => {
  const key = ++lists;
  const sent = async (props) => {
    await new Promise((tell) => render(h(Fragment, null, h(List, { key, label: "Apps", variant: "framed", ...props }), h(Rendered, { tell: () => tell() }))));
    await new Promise((r) => setImmediate(r));
    const spliced = batches.splice(0).flatMap((b) => b.ops).filter((o) => o[0] === "rd");
    sent.id ??= spliced[0]?.[1];
    return spliced.flatMap((o) => o[4]);
  };
  return sent;
};

test("headings are records that are no items, and empty sections send none", async () => {
  const records = await list()({ sections: [{ id: "s", title: "Suggested", items: items(0, 1) }, { id: "e", title: "Empty", items: [] }, { id: "o", title: "Other Apps", note: "Not listed", items: items(1, 1) }] });
  assert.deepEqual(records.map((r) => [r.key, r.isHeading, r.isItem, r.title, r.note]), [
    ["section:s", true, false, "Suggested", ""],
    ["i0", false, true, "App 0", ""],
    ["section:o", true, false, "Other Apps", "Not listed"],
    ["i1", false, true, "App 1", ""],
  ]);
});

test("items without sections have no heading", async () => {
  const records = await list()({ items: items(0, 2) });
  assert.deepEqual(records.map((r) => r.key), ["i0", "i1"]);
});

test("a row is heard as its title and accessory, or as the app says", async () => {
  const records = await list()({ items: [{ id: "a", title: "Notes", accessory: "Your default" }, { id: "b", title: "Text", spoken: "Text, From Store" }] });
  assert.deepEqual(records.map((r) => r.spoken), ["Notes, Your default", "Text, From Store"]);
});

test("an app has a picture's place and the plate, an icon has its sign, and neither has neither", async () => {
  const records = await list()({ items: [{ id: "a", title: "A", app: { icon: undefined } }, { id: "b", title: "B" }] });
  assert.deepEqual(records.map((r) => [r.hasPicture, r.hasPlate, r.glyph]), [[true, true, null], [false, false, null]]);
});

test("a press chooses, a second press opens, and a row that cannot be chosen does neither", async () => {
  const sent = list();
  const calls = [];
  await sent({
    items: [{ id: "a", title: "A" }, { id: "b", title: "B", isDisabled: true }],
    onSelectionChange: (ids) => calls.push(["chose", ids]),
    onOpen: (ids) => calls.push(["opened", ids]),
  });
  const press = (key, count) => event({ t: "row", id: sent.id, key, action: 0, count });
  press("b", 1);
  press("b", 2);
  assert.deepEqual(calls, []);
  press("a", 1);
  assert.deepEqual(calls, [["chose", ["a"]]]);
  await new Promise((r) => setTimeout(r, 20));
  press("a", 2);
  assert.deepEqual(calls.slice(1), [["opened", ["a"]]]);
});
