// Which records a list sends (src/list.tsx) when its app makes its items anew at each render, as an
// app that maps a query's rows does: those that differ, and no other (T926). The list and the
// reconciler are bundled together, as an app is built, against a fake native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, Fragment, useEffect } from "react";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

const pkg = fileURLToPath(new URL("..", import.meta.url));
// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { List } from "./src/list.tsx";
      export { render } from "@rouge-kit/react";
      export { msg, setLanguage } from "@rouge-kit/intl";
      export { file, folder } from "@rouge-kit/icons";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "list.mjs"),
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
const { List, render, msg, setLanguage, file, folder } = await import(pathToFileURL(join(dir, "list.mjs")).href);

/** Beside a list: tells that the render it is part of is on screen. */
const Rendered = ({ tell }) => { useEffect(tell); return null; };

/** A list of the test's own: each call renders it and gives the records that sends (as
 *  table-records.test.mjs, where the wait is explained). `id` is its node's, for events. */
let lists = 0;
const list = () => {
  const key = ++lists;
  const sent = async (props) => {
    await new Promise((tell) => render(h(Fragment, null, h(List, { key, label: "Notes", selected: ["b"], ...props }), h(Rendered, { tell: () => tell() }))));
    await new Promise((r) => setImmediate(r));
    const spliced = batches.splice(0).flatMap((b) => b.ops).filter((o) => o[0] === "rd");
    sent.id ??= spliced[0]?.[1];
    return spliced.flatMap((o) => o[4]);
  };
  return sent;
};

/** Four notes, made anew at each call; `b` and `c` have no title and show a localized one. */
const notes = (change = {}) => ["a", "b", "c", "d"].map((id) => ({
  id, title: "bc".includes(id) ? msg("untitled", "Untitled") : `Note ${id}`, subtitle: `Text of ${id}`, icon: file, ...change[id],
}));
const keys = (records) => records.map((r) => r.key);

test("items made anew with nothing changed send no record, localized titles among them", async () => {
  const sent = list();
  assert.deepEqual(keys(await sent({ items: notes() })), ["a", "b", "c", "d"]);
  assert.deepEqual(await sent({ items: notes() }), []);
});

test("one edit sends one record", async () => {
  const sent = list();
  await sent({ items: notes() });
  assert.deepEqual((await sent({ items: notes({ d: { subtitle: "Other" } }) })).map((r) => [r.key, r.subtitle]), [["d", "Other"]]);
});

test("each thing a row shows is sent when it changes, alone", async () => {
  for (const [change, field, value] of [
    [{ title: "Shopping" }, "title", "Shopping"],
    [{ title: msg("empty", "Empty") }, "title", "Empty"],
    [{ subtitle: undefined }, "hasSubtitle", false],
    [{ icon: undefined }, "hasIcon", false],
    [{ isIconFilled: true }, "isIconFilled", true],
    [{ iconTone: "accent" }, "iconInk", "accent"],
    [{ accessory: 0 }, "accessory", "0"],
    [{ avatar: "QC" }, "avatar", "QC"],
    [{ badge: 2 }, "badge", "2"],
    [{ isDisabled: true }, "sel", "off"],
  ]) {
    const sent = list();
    await sent({ items: notes() });
    const records = await sent({ items: notes({ c: change }) });
    assert.deepEqual(records.map((r) => [r.key, r[field]]), [["c", value]], JSON.stringify(change));
    // And back.
    assert.deepEqual(keys(await sent({ items: notes() })), ["c"], JSON.stringify(change));
  }
});

test("an icon's ink is its row's or its own tone, by the selection", async () => {
  const items = notes({ a: { iconTone: "accent" }, b: { iconTone: "secondary" }, c: { iconTone: "primary" }, d: { iconTone: "accent", isDisabled: true } });
  for (const [props, inks] of [
    [{ selected: [] }, ["accent", "secondary", "row", "row"]],
    // On a gray fill (an accent list without the focus among them) its own tone; on the tint the row's
    // ink, the tone again in an inactive window. The accent with the focus: test/row-icon-ink.mjs.
    [{ selected: ["a", "b", "c"], look: "fill" }, ["accent", "secondary", "row", "row"]],
    [{ selected: ["a", "b", "c"], look: "tint" }, ["row-accent", "row-secondary", "row", "row"]],
    [{ selected: ["a", "b", "c"], look: "accent" }, ["accent", "secondary", "row", "row"]],
  ]) {
    const records = await list()({ items, selectionMode: "multiple", ...props });
    assert.deepEqual(records.map((r) => r.iconInk), inks, JSON.stringify(props));
  }
  assert.deepEqual((await list()({ items: notes() })).map((r) => [r.iconInk, r.isIconFilled]), Array(4).fill(["row", false]), "an item that asks for nothing");
});

test("another icon is sent", async () => {
  const sent = list();
  await sent({ items: notes() });
  const [record, ...others] = await sent({ items: notes({ a: { icon: folder } }) });
  assert.equal(record.key, "a");
  assert.deepEqual(others, []);
});

test("a value inside a localized text is sent when it changes, and what a badge counts", async () => {
  const sent = list();
  const count = (n) => notes({ c: { title: msg("count", "Notes: {$n}", { n }) } });
  await sent({ items: count(1) });
  assert.deepEqual(await sent({ items: count(1) }), []);
  assert.deepEqual((await sent({ items: count(2) })).map((r) => [r.key, r.title]), [["c", "Notes: 2"]]);
  // Seen by a screen reader alone.
  const label = (text) => notes({ a: { badge: 2, badgeLabel: msg("unread", text) } });
  await sent({ items: label("2 unread") });
  assert.deepEqual((await sent({ items: label("2 new") })).map((r) => [r.key, r.name]), [["a", "Note a, 2 new"]]);
});

test("another selected row sends the rows it changes", async () => {
  const sent = list();
  await sent({ items: notes() });
  const marks = (records) => records.map((r) => [r.key, r.isSelected]);
  assert.deepEqual(marks(await sent({ items: notes(), selected: ["d"] })), [["b", false], ["c", false], ["d", true]]);
  // With none left the keyboard's ring goes to the first row: one splice, from it to the row let go.
  assert.deepEqual(marks(await sent({ items: notes(), selected: [] })), [["a", false], ["b", false], ["c", false], ["d", false]]);
});

test("a disabled row is never told as selected, whatever the app names", async () => {
  const sent = list();
  // The same objects at each render, so that a record is kept without being made again.
  const items = notes({ d: { isDisabled: true } });
  const told = [];
  for (const selected of [[], ["d"], ["a"], ["a", "d"], ["d"], []]) {
    told.push(...await sent({ items, selected, selectionMode: "multiple" }));
  }
  const last = (key) => told.findLast((r) => r.key === key);
  assert.deepEqual(told.filter((r) => r.key === "d").map((r) => [r.sel, r.isSelected]).filter(([sel, isSelected]) => sel !== "off" || isSelected), []);
  assert.deepEqual([last("a").isSelected, last("d").isSelected], [false, false]);
  assert.ok(told.some((r) => r.key === "a" && r.isSelected));
});

test("items made anew in another language send their new text", async () => {
  const sent = list();
  await sent({ items: notes() });
  setLanguage("pseudo-long");
  try {
    const records = await sent({ items: notes() });
    assert.deepEqual(records.filter((r) => r.title.startsWith("⟦")).map((r) => r.key), ["b", "c"]);
  } finally {
    setLanguage("en");
    // What is drawn follows the change: its batch is this test's, not the next one's.
    await new Promise((r) => setImmediate(r));
    batches.length = 0;
  }
});

test("a row whose record is not sent again calls the handler given last", async () => {
  const sent = list();
  const calls = [];
  await sent({ items: notes(), onSelectionChange: (ids) => calls.push(["first", ids]) });
  assert.deepEqual(await sent({ items: notes(), onSelectionChange: (ids) => calls.push(["second", ids]) }), []);
  event({ t: "row", id: sent.id, key: "d", action: 0 });
  assert.deepEqual(calls, [["second", ["d"]]]);
});
