// When a table prepares its rows' records (src/table.tsx, src/selectable.ts), and which it sends: not
// again for a render that changes nothing, whatever new arrays, rows and columns the app gives, and for
// a picture that arrives though the app's columns are the same ones; and what presses leave when the app
// holds the selection and its handler throws or renders at once (T1217); and what a menu for the rows
// changes in them (T1670). The table and the reconciler are bundled together, as an app is built, against
// a fake native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, Fragment, useEffect, useState } from "react";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

const pkg = fileURLToPath(new URL("..", import.meta.url));
// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { ContextMenu } from "./src/contextMenu.tsx";
      export { Table } from "./src/table.tsx";
      export { decodedImage, instantly, render } from "@rouge-kit/react";
      export { file, folder } from "@rouge-kit/icons";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "table.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});

const batches = [];
let puts = 0;
let event;
globalThis.__kitHost = {
  connect(listener) { event = (e) => listener(JSON.stringify(e)); },
  apply(batch) { batches.push(JSON.parse(batch)); },
  request() { return "null"; },
  dropBytes() {},
  putPixels() {
    const id = ++puts;
    return { id, release() {} };
  },
};
const { ContextMenu, Table, decodedImage, instantly, render, file, folder } = await import(pathToFileURL(join(dir, "table.mjs")).href);

/** Beside a table: tells that the render it is part of is on screen. */
const Rendered = ({ tell }) => { useEffect(tell); return null; };

/** A table of the test's own: each call renders it and gives the records that sends (`id` is its
 *  list's node and `grid` the table's own, for events). It waits for the render itself and not for a
 *  time: on a busy machine React does one in several turns, and what it sent late was read as the
 *  next one's. */
let tables = 0;
const table = () => {
  const key = ++tables;
  const sent = async (props) => {
    await new Promise((tell) => render(h(Fragment, null, h(Table, { key, label: "Files", rowKey, columns: COLUMNS, ...props }), h(Rendered, { tell: () => tell() }))));
    // A render that a layout effect asks for, and the batches, are done by the end of this turn.
    await new Promise((r) => setImmediate(r));
    const ops = batches.splice(0).flatMap((b) => b.ops);
    const spliced = ops.filter((o) => o[0] === "rd");
    sent.id ??= spliced[0]?.[1];
    sent.grid ??= ops.find((o) => o[0] === "c" && o[3].role === "grid")?.[1];
    return spliced.flatMap((o) => o[4]);
  };
  return sent;
};

/** Rows that count how often one of them is read. */
const counted = (rows) => {
  const count = { reads: 0 };
  const proxy = new Proxy(rows, {
    get(target, key) {
      if (typeof key === "string" && /^\d+$/.test(key)) count.reads++;
      return Reflect.get(target, key);
    },
  });
  return [proxy, count];
};

const rowKey = (r) => r.id;
const COLUMNS = [{ id: "name", title: "Name", value: (r) => r.name, icon: () => file }];
const ROWS = ["a", "b", "c", "d"].map((id) => ({ id, name: `File ${id}` }));

test("a render that changes nothing reads no row and sends none", async () => {
  const sent = table();
  const [rows, count] = counted(ROWS);
  assert.equal((await sent({ rows, selected: ["b"] })).length, 4);
  count.reads = 0;
  // The same keys in another array, as an app that works its selection out at each render gives them.
  assert.deepEqual(await sent({ rows, selected: ["b"] }), []);
  assert.equal(count.reads, 0);
});

test("another selection from the app sends the rows it changes", async () => {
  const sent = table();
  await sent({ rows: ROWS, selected: ["b"] });
  const marks = (records) => records.map((r) => [r.key, r.isSelected]);
  assert.deepEqual(marks(await sent({ rows: ROWS, selected: ["d"] })), [["b", false], ["c", false], ["d", true]]);
  // With none left the keyboard's ring goes to the first row: one splice, from it to the row let go.
  assert.deepEqual(marks(await sent({ rows: ROWS, selected: [] })), [["a", false], ["b", false], ["c", false], ["d", false]]);
  // As many keys as before, but not the same.
  await sent({ rows: ROWS, selected: ["a"] });
  assert.deepEqual(marks(await sent({ rows: ROWS, selected: ["b"] })), [["a", false], ["b", true]]);
});

test("a picture that arrives is sent with its row alone, the app's columns being the same", async () => {
  const sent = table();
  const picture = () => decodedImage({ width: 1, height: 1, rgba: new Uint8Array(4) }).image;
  const pictures = new Map([["a", picture()]]);
  const columns = [{ ...COLUMNS[0], picture: (r) => pictures.get(r.id) }];
  const shown = (records) => records.map((r) => [r.key, r.p0?.pixels ?? null]);
  assert.deepEqual(shown(await sent({ rows: ROWS, columns })), [["a", 1], ["b", null], ["c", null], ["d", null]]);
  assert.deepEqual(await sent({ rows: ROWS, columns }), []);
  pictures.set("c", picture());
  assert.deepEqual(shown(await sent({ rows: ROWS, columns })), [["c", 2]]);
  // Another in its place, and then none.
  pictures.set("c", picture());
  assert.deepEqual(shown(await sent({ rows: ROWS, columns })), [["c", 3]]);
  pictures.delete("a");
  assert.deepEqual(shown(await sent({ rows: ROWS, columns })), [["a", null]]);
});

test("a row that changes, or goes, takes its selection with it", async () => {
  const sent = table();
  await sent({ rows: ROWS, selected: ["b"] });
  const renamed = ROWS.map((r) => (r.id === "b" ? { ...r, name: "Other" } : r));
  assert.deepEqual((await sent({ rows: renamed, selected: ["b"] })).map((r) => [r.key, r.c0, r.isSelected]), [["b", "Other", true]]);
  // Gone while the app still names it: selected again when it is back.
  assert.deepEqual((await sent({ rows: ROWS.filter((r) => r.id !== "b"), selected: ["b"] })).filter((r) => r.isSelected), []);
  assert.deepEqual((await sent({ rows: ROWS, selected: ["b"] })).filter((r) => r.isSelected).map((r) => r.key), ["b"]);
});

test("a name edited in its row reads no row again, and sends none", async () => {
  const sent = table();
  const [rows, count] = counted(ROWS);
  const edit = (more) => ({ row: "b", column: "name", label: "Name", text: "File b", onCommit() {}, onCancel() {}, ...more });
  // The table has the focus, as when Return opens the edit.
  const given = { rows, selected: ["b"] };
  await sent(given);
  event({ t: "focuswithin", id: sent.grid, on: true });
  assert.deepEqual((await sent(given)).map((r) => r.key), ["b"]);
  count.reads = 0;
  assert.deepEqual(await sent({ ...given, edit: edit() }), []);
  // Another object at each render, as an app gives it; then a refused name.
  assert.deepEqual(await sent({ ...given, edit: edit() }), []);
  assert.deepEqual(await sent({ ...given, edit: edit({ error: "Name already in use." }) }), []);
  assert.deepEqual(await sent(given), []);
  assert.equal(count.reads, 0);
});

/** The rows and the columns made anew at each call, as by an app that makes them while it renders. */
const anew = (change = {}, column = {}) => ({
  rows: ROWS.map((r) => ({ ...r, size: 1, ...change[r.id] })),
  columns: [
    { id: "name", title: "Name", value: (r) => r.name, icon: (r) => (r.isFolder ? folder : file), iconTone: (r) => (r.isFolder ? "accent" : "secondary"), ...column },
    { id: "size", title: "Size", value: (r) => `${r.size} KB`, isNumeric: true },
  ],
});
const keys = (records) => records.map((r) => r.key);

test("rows and columns made anew with nothing changed send no record", async () => {
  const sent = table();
  assert.deepEqual(keys(await sent({ ...anew(), selected: ["b"] })), ["a", "b", "c", "d"]);
  assert.deepEqual(await sent({ ...anew(), selected: ["b"] }), []);
});

test("each thing a row shows is sent when it changes, alone", async () => {
  for (const [change, field, value] of [
    [{ name: "Other" }, "c0", "Other"],
    [{ size: 2 }, "c1", "2 KB"],
    [{ isFolder: true }, "gi", "accent"],
  ]) {
    const sent = table();
    await sent(anew());
    assert.deepEqual((await sent(anew({ c: change }))).map((r) => [r.key, r[field]]), [["c", value]], JSON.stringify(change));
    assert.deepEqual(keys(await sent(anew())), ["c"], JSON.stringify(change));
  }
  // The icon by itself, the disabled look, and the selection.
  const sent = table();
  const plain = { iconTone: undefined };
  await sent({ ...anew({}, plain), selected: ["b"] });
  assert.deepEqual(keys(await sent({ ...anew({ d: { isFolder: true } }, plain), selected: ["b"] })), ["d"]);
  assert.deepEqual((await sent({ ...anew({ d: { isFolder: true } }, plain), selected: ["b"], isDisabled: (r) => r.id === "a" })).map((r) => [r.key, r.sel]), [["a", "off"]]);
  assert.deepEqual((await sent({ ...anew({ d: { isFolder: true } }, plain), selected: ["c"], isDisabled: (r) => r.id === "a" })).map((r) => [r.key, r.isSelected]), [["b", false], ["c", true]]);
  // A disabled row's icon has the row's ink, whatever its tone, and its tone again after.
  await sent({ ...anew({ d: { isFolder: true } }), selected: ["c"] });
  assert.deepEqual((await sent({ ...anew({ d: { isFolder: true } }), selected: ["c"], isDisabled: (r) => r.id === "d" })).map((r) => [r.key, r.gi]), [["d", "row"]]);
  assert.deepEqual((await sent({ ...anew({ d: { isFolder: true } }), selected: ["c"] })).map((r) => [r.key, r.gi]), [["d", "accent"]]);
});

test("a row whose item is not there is sent as absent, at rest and selected", async () => {
  const sent = table();
  const given = { ...anew({ d: { isFolder: true } }), selected: ["b"] };
  const marks = (records) => records.map((r) => [r.key, r.sel, r.ink, r.gi]);
  await sent(given);
  const isAbsent = (r) => r.id === "d";
  assert.deepEqual(marks(await sent({ ...given, isAbsent })), [["d", "rest", "absent", "row"]]);
  // Selected, it has the shape of any other row, and keeps its own ink.
  const selected = (await sent({ ...given, isAbsent, selected: ["b", "d"] })).find((r) => r.key === "d");
  const plain = (await table()({ ...given, selected: ["b", "d"] })).find((r) => r.key === "d");
  assert.deepEqual(marks([selected, plain]), [["d", plain.sel, "absent", "row"], ["d", plain.sel, "row", plain.gi]]);
  assert.notEqual(plain.gi, "row");
  // Disabled as well, it is a disabled row.
  await sent({ ...given, isAbsent });
  assert.deepEqual(marks(await sent({ ...given, isAbsent, isDisabled: isAbsent })), [["d", "off", "row", "row"]]);
});

test("another width for a column makes no record again", async () => {
  const sent = table();
  let made = 0;
  const columns = (width) => [{ id: "name", title: "Name", width, isResizable: true, value: (r) => (made++, r.name) }, { id: "id", title: "Id", value: (r) => r.id }];
  await sent({ rows: ROWS, columns: columns(200) });
  made = 0;
  assert.deepEqual(await sent({ rows: ROWS, columns: columns(210) }), []);
  assert.equal(made, 0);
});

test("a row whose record is not sent again calls the handlers given last", async () => {
  const calls = [];
  const given = (name) => ({ ...anew(), onSelectionChange: (ids) => calls.push([name, ids]), onOpen: (ids) => calls.push([name, "open", ids]) });
  const sent = table();
  await sent(given("first"));
  assert.deepEqual(await sent(given("second")), []);
  event({ t: "row", id: sent.id, key: "d", action: 0 });
  await new Promise((r) => setImmediate(r));
  event({ t: "row", id: sent.id, key: "d", action: 0, count: 2 });
  assert.deepEqual(calls, [["second", ["d"]], ["second", "open", ["d"]]]);
  // The row's action Open (its number follows the press's) selects and opens another row at once.
  await new Promise((r) => setImmediate(r));
  calls.length = 0;
  event({ t: "row", id: sent.id, key: "b", action: 1 });
  assert.deepEqual(calls, [["second", ["b"]], ["second", "open", ["b"]]]);
});

/** A table whose app holds "a" and \`takes\` what it is told, its presses sent as the host does. */
async function pressed(takes) {
  const app = { opened: [], selected: ["a"], cursor: undefined };
  const sent = table();
  const App = () => {
    const [selected, setSelected] = useState(["a"]);
    app.selected = selected;
    app.set = setSelected;
    // In the gray look, whose cursor row draws the ring: the records tell the cursor by it.
    return h(Table, { label: "Files", look: "fill", rowKey, columns: COLUMNS, rows: ROWS, selected, onOpen: (keys) => app.opened.push(...keys), onSelectionChange: (keys) => takes(keys, setSelected) });
  };
  const settle = async () => {
    // Commits what the event asked for now: a later turn of React's own may not be the next one.
    instantly(() => {});
    await new Promise((r) => setImmediate(r));
    for (const record of batches.splice(0).flatMap((b) => b.ops).flatMap((o) => (o[0] === "rd" ? o[4] : []))) {
      if (record.isCursor) app.cursor = record.key;
    }
  };
  await new Promise((tell) => render(h(Fragment, null, h(App, { key: ++tables }), h(Rendered, { tell: () => tell() }))));
  await new Promise((r) => setImmediate(r));
  const ops = batches.splice(0).flatMap((b) => b.ops);
  // The last: the table of the test before may still have sent in this time.
  const list = ops.findLast((o) => o[0] === "rd")[1];
  // The row's handlers by number: 0 its press, 1 its Open action.
  app.press = async (key, more = {}, action = 0) => {
    event({ t: "row", id: list, key, action, ...more });
    await settle();
  };
  app.later = async (keys) => {
    instantly(() => app.set(keys));
    await settle();
  };
  return app;
}

test("a press the app's handler throws at opens nothing, and the next Shift-press goes from the selection", async (t) => {
  let refuses = false;
  t.mock.method(console, "error", () => {});
  const app = await pressed((keys, set) => {
    if (refuses) throw new Error("busy");
    set(keys);
  });
  await app.press("a");
  refuses = true;
  await app.press("c", { count: 2 });
  await app.press("c", {}, 1);
  refuses = false;
  assert.deepEqual(app.opened, []);
  assert.deepEqual(app.selected, ["a"]);
  await app.press("b", { shift: true });
  assert.deepEqual(app.selected, ["a", "b"]);
  await app.press("c", { count: 2 });
  assert.deepEqual(app.opened, ["c"], "the same press, once the app takes it");
});

test("an app that renders at once in its handler keeps the list's anchor and cursor", async () => {
  const app = await pressed((keys, set) => instantly(() => set(keys)));
  await app.press("a");
  await app.press("c", { shift: true });
  assert.equal(app.cursor, "c");
  await app.press("b", { shift: true });
  assert.deepEqual(app.selected, ["a", "b"]);
});

test("an open menu outlines the row it is about and no selected one, puts the keyboard's ring away, and sends no other row", async () => {
  // What an event sends, the rows' records and a menu that opened, once records came and nothing more:
  // each event here changes a row.
  const after = async (e) => {
    batches.splice(0);
    if (e) event(e);
    const turn = () => new Promise((r) => setTimeout(r, 10));
    for (let i = 0; i < 300 && !batches.some((b) => b.ops.some((o) => o[0] === "rd")); i++) await turn();
    await turn();
    return batches.splice(0).flatMap((b) => b.ops);
  };
  const marks = (ops) => ops.filter((o) => o[0] === "rd").flatMap((o) => o[4]).map((r) => [r.key, r.isCursor, !!r.isOutlined]);
  const menuIn = (ops) => ops.find((o) => o[0] === "c" && o[3].overlay)?.[1];
  const entries = (rows) => [{ value: "act", label: `Act on ${rows.length}` }];
  render(h(ContextMenu, { label: "File", entries, onAction() {} }, h(Table, { label: "Files", rowKey, columns: COLUMNS, rows: ROWS, defaultSelected: ["b"] })));
  const made = await after();
  const list = made.find((o) => o[0] === "rd")[1];
  // The numbers of a row's two presses in the template.
  const [press, context] = ["press", "context"].map((name) => Number(JSON.stringify(made).match(new RegExp(`"${name}":(\\d+)`))?.[1]));

  // The selection says by itself that the menu is about it: the row is sent for its ink, now the accent.
  const onSelected = await after({ t: "row", id: list, key: "b", action: context, at: [10, 20] });
  assert.ok(menuIn(onSelected));
  assert.deepEqual(marks(onSelected), [["b", false, false]]);
  await after({ t: "dismiss", id: menuIn(onSelected) });

  // Taken out of the selection, a row keeps the keyboard, and its ring.
  assert.deepEqual(marks(await after({ t: "row", id: list, key: "b", action: press, cmd: true })), [["b", true, false]]);
  const onOther = await after({ t: "row", id: list, key: "c", action: context, at: [10, 20] });
  assert.deepEqual(marks(onOther), [["b", false, false], ["c", false, true]]);
  assert.deepEqual(marks(await after({ t: "dismiss", id: menuIn(onOther) })), [["b", true, false], ["c", false, false]]);
});
