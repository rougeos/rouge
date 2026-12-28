// Icons drawn in colors in the rows of a table and a list and in the tiles of the icon grid (T2386;
// src/useDrawnIcons.ts): what a row's record names, that each picture is drawn once however many rows
// show it, that all are there in the first frame, however long that takes, and that those of a size or a
// scale that nothing shows any more are let go, but for the last two. The controls and the
// reconciler are bundled together, as an app is built, against a fake native host.
import { afterEach, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { createElement as h, useEffect } from "react";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

setFlagsFromString("--expose-gc");
const collect = runInNewContext("gc");

const pkg = fileURLToPath(new URL("..", import.meta.url));
// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { drawnIcons, FolderIcon, IconGrid, List, SelectionLookContext, Table } from "./src/index.ts";
      export { decodedImage, render } from "@rouge-kit/react";
      export { file } from "@rouge-kit/icons";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "icons.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});

const batches = [];
/** What was drawn, in order: which icon, its side in pixels, and what JavaScript holds of it, while it
 *  does. */
const drawn = [];
let msPerDrawing = 0;
// The time goes on only while the fake host draws, so that no loaded machine changes what is drawn.
let now = 0;
performance.now = () => now;
let event;
let numbers = 0;
const hold = () => {
  const id = ++numbers;
  return { id, release() {} };
};
globalThis.__kitHost = {
  connect(listener) { event = (e) => listener(JSON.stringify(e)); },
  apply(batch) { batches.push(JSON.parse(batch)); },
  request() { return "null"; },
  dropBytes() {},
  putPixels: hold,
  drawOwnSvg(svg, side) {
    now += msPerDrawing;
    const held = hold();
    drawn.push({ id: held.id, name: names.get(svg), side, held: new WeakRef(held) });
    return held;
  },
};
const { drawnIcons, FolderIcon, IconGrid, List, SelectionLookContext, Table, decodedImage, render, file } = await import(pathToFileURL(join(dir, "icons.mjs")).href);

const { folder, documents, downloads, projects } = drawnIcons;
/** Which icon a drawing is of. The plain folder is the same one at every size. */
const names = new Map(Object.entries({ folder, documents, downloads, projects }).flatMap(([name, icon]) => [
  [icon.svg({ isSmall: false, isOnAccent: false, accent: "#f0b100" }), `large ${name}`],
  [icon.svg({ isSmall: true, isOnAccent: false, accent: "#f0b100" }), name],
  [icon.svg({ isSmall: true, isOnAccent: true, accent: "#f0b100" }), `${name} on the accent`],
]));

/** Tells that the render it is part of is on screen. */
const Rendered = ({ tell }) => { useEffect(tell); return null; };

const FOCUSED = { focus: true };
const turn = () => new Promise((r) => setImmediate(r));
/** Renders `elements`, drawn as with the focus, and gives the operations that sends. */
const show = async (...elements) => {
  await new Promise((tell) => render(h(SelectionLookContext.Provider, { value: FOCUSED }, ...elements, h(Rendered, { tell: () => tell() }))));
  await turn();
  return batches.splice(0).flatMap((b) => b.ops);
};
afterEach(async () => {
  await show();
  // What a test drew stays for the next one, unless two other sizes were shown since.
  for (const size of [200, 220]) await show(h(FolderIcon, { key: "other", size }));
  await show();
  drawn.length = 0;
});
const records = (ops) => ops.filter((o) => o[0] === "rd").flatMap((o) => o[4]);
/** What was drawn since the last call. */
const news = () => drawn.splice(0);

const DRAWN = [folder, documents, downloads, projects];
const ROWS = Array.from({ length: 10_000 }, (_, i) => ({ id: `r${i}`, name: `Item ${i}`, icon: i % 5 === 4 ? file : DRAWN[i % 5] }));
const COLUMNS = [{ id: "name", title: "Name", value: (r) => r.name, icon: (r) => r.icon }];
const table = (props) => h(Table, { key: "table", label: "Files", rowKey, rows: ROWS, columns: COLUMNS, selected: [], ...props });
const rowKey = (r) => r.id;
const list = (props) => h(List, { key: "list", label: "Places", items: ROWS.map(({ id, name, icon }) => ({ id, title: name, icon })), selected: [], ...props });
/** A record's icon as it names it. */
const icon = (r) => [r.key, r.d0?.pixels ?? r.drawing?.pixels, r.a0?.pixels ?? r.drawingOnAccent?.pixels];

for (const [name, control, sign] of [["table", table, "g0"], ["list", list, "glyph"]]) {
  test(`a ${name} of ten thousand rows draws each icon once, and its rows name it`, async () => {
    const sent = records(await show(control()));
    assert.equal(sent.length, 10_000);
    const made = news();
    // The tile of 16 points with room for its shadow, at scale 1.
    assert.deepEqual(made.map((d) => [d.name, d.side]), [["folder", 20], ["documents", 20], ["downloads", 20], ["projects", 20]]);
    const ids = made.map((d) => d.id);
    assert.deepEqual(sent.slice(0, 7).map(icon), [0, 1, 2, 3, undefined, 0, 1].map((n, i) => [`r${i}`, ids[n], undefined]));
    assert.deepEqual(new Set(sent.map((r) => icon(r)[1])), new Set([...ids, undefined]));
    // A row has a sign or a drawing, never both, and a row with a sign carries nothing for the other.
    assert.ok(sent.every((r, i) => (r[sign] !== null) === (i % 5 === 4)));
    assert.ok(!["d0", "a0", "drawing", "drawingOnAccent"].some((field) => field in sent[4]));
    // The same again: nothing is drawn and nothing is sent.
    assert.deepEqual(records(await show(control())), []);
    assert.deepEqual(news(), []);
  });

  test(`a selected row of a ${name} has a pale drawing beside the ordinary one, in the accent alone`, async () => {
    await show(control());
    const [, ordinary] = icon(records(await show(control({ selected: ["r0"] }))).find((r) => r.key === "r0"));
    const pale = news().at(-1);
    assert.equal(pale.name, "folder on the accent");
    // The next one like it is drawn from the same two; the one before has the ordinary one alone.
    const moved = records(await show(control({ selected: ["r5"] })));
    assert.deepEqual([moved[0], moved.at(-1)].map(icon), [["r0", ordinary, undefined], ["r5", ordinary, pale.id]]);
    // On a gray fill and on a tint, and a sign on the accent: none.
    for (const props of [{ look: "fill", selected: ["r0"] }, { look: "tint", selected: ["r0"] }, { selected: ["r4"] }]) {
      const changed = records(await show(control(props)));
      assert.ok(changed.length > 0 && changed.every((r) => icon(r)[2] === undefined), JSON.stringify(props));
    }
    assert.deepEqual(news(), []);
  });
}

test("a thumbnail stands over a drawn icon, which is still named under it", async () => {
  const picture = decodedImage({ width: 1, height: 1, rgba: new Uint8Array(4) }).image;
  const columns = [{ ...COLUMNS[0], picture: (r) => (r.id === "r1" ? picture : undefined) }];
  const ops = await show(table({ columns }));
  const [r0, r1] = records(ops);
  assert.deepEqual([r0.p0, r1.p0], [null, { pixels: picture.toJSON().pixels }]);
  assert.ok(r0.d0 && r1.d0);
  // Each part of the icon's place is shown only without a picture, and only with what it draws.
  const shown = [];
  JSON.stringify(ops.find((o) => o[0] === "c" && o[2] === "tlist")[3].template, (_, v) => {
    if (v?.kind === "image" || v?.kind === "icon") shown.push([v.kind, v.bind.shown]);
    return v;
  });
  const without = (field) => ({ case: { not: { not: { f: "p0" } } }, cases: { false: { f: field } }, else: { lit: false } });
  assert.deepEqual(shown, [["icon", without("g0")], ["image", without("d0")], ["image", without("a0")], ["image", { f: "p0" }]]);
});

test("a row whose name is edited keeps its drawing, the pale one on the accent", async () => {
  const [, ordinary] = icon(records(await show(table({ selected: ["r0"] })))[0]);
  const pale = news().find((d) => d.name === "folder on the accent").id;
  const edit = { row: "r0", column: "name", label: "Name", text: "Item 0", onCommit() {}, onCancel() {} };
  const ops = await show(table({ selected: ["r0"], edit }));
  // The row is elements of its own then, made beside the list's.
  const made = ops.filter((o) => o[0] === "c" && o[2] === "image").map((o) => o[3].image.source.pixels);
  assert.deepEqual(made, [ordinary, pale]);
});

/** The icon grid with its lines, once its width is told: `columns` places. */
const grid = async (items, columns, props) => {
  const element = h(IconGrid, { key: "grid", label: "Files", items, itemKey: rowKey, title: (r) => r.name, icon: (r) => r.icon, iconSize: 96, ...props });
  const ruler = (await show(element)).find((o) => o[0] === "c" && o[2] === "tlist");
  event({ t: "range", id: ruler[1], first: 0, last: columns + 1 });
  await turn();
  await turn();
  return element;
};

test("a grid's tile names its drawing, the ordinary one when it is selected too", async () => {
  await grid(ROWS.slice(0, 5), 4, { selected: ["r1"] });
  const [first, second] = records(batches.splice(0).flatMap((b) => b.ops));
  const made = news();
  assert.deepEqual(made.map((d) => [d.name, d.side]), [["folder", 120], ["large documents", 120], ["large downloads", 120], ["large projects", 120]]);
  assert.deepEqual([first.d0, first.d1, first.d2, first.d3].map((d) => d.pixels), made.map((d) => d.id));
  assert.ok(first.s1 === "a" && second.g0 && !("d0" in second));
});

test("every tile and every folder has its drawing in the first lines and the first frame, however long that takes", async () => {
  const names = ["folder", "large documents", "large downloads", "large projects", "folder", "large documents"];
  const six = names.map((_, i) => ({ id: `r${i}`, name: `Item ${i}`, icon: { svg: DRAWN[i % 4].svg } }));
  msPerDrawing = 50;
  try {
    await grid(six, 6);
    const [line] = records(batches.splice(0).flatMap((b) => b.ops));
    assert.deepEqual([0, 1, 2, 3, 4, 5].map((i) => drawn.find((d) => d.id === line[`d${i}`]?.pixels)?.name), names);
    news();
    const kinds = [undefined, "documents", "downloads", "projects"];
    const ops = await show(...kinds.flatMap((kind) => [32, 80].map((size) => h(FolderIcon, { key: `${kind}${size}`, kind, size }))));
    const shown = ops.filter((o) => o[0] === "c" && o[2] === "image").map((o) => o[3].image.source.pixels);
    assert.equal(shown.length, 8);
    assert.deepEqual(shown, news().map((d) => d.id));
  } finally {
    msPerDrawing = 0;
  }
});

test("the pictures of a size that nothing shows any more stay for the last two, and the others are let go", async () => {
  /** The sides whose pictures are still held. Rendered three times: React keeps what the last render
   *  made beside what this one did. */
  const held = async (...elements) => {
    for (let i = 0; i < 3; i++) await show(...elements);
    collect();
    await turn();
    collect();
    return drawn.filter((d) => d.held.deref()).map((d) => d.side).sort((a, b) => a - b);
  };
  const icon = (key, size) => h(FolderIcon, { key, size: (size * 1024) / 832 });
  const rows = Array(4).fill(20);
  // Two that show the same have one picture.
  assert.deepEqual(await held(table(), icon("a", 48), icon("b", 48)), [...rows, 60]);
  assert.deepEqual(await held(table(), icon("a", 64)), [...rows, 60, 80]);
  assert.deepEqual(await held(table(), icon("a", 80)), [...rows, 60, 80, 100]);
  assert.deepEqual(await held(table(), icon("a", 96)), [...rows, 80, 100, 120]);
  // Back to one that stayed: nothing is drawn. It is then the last one shown.
  const count = drawn.length;
  assert.deepEqual(await held(table(), icon("a", 80)), [...rows, 80, 100, 120]);
  assert.equal(drawn.length, count);
  assert.deepEqual(await held(table(), icon("a", 72)), [...rows, 90, 100, 120]);
  // Another scale is other sizes.
  event({ t: "displayscale", scale: 2 });
  await turn();
  const rowsAt2 = Array(4).fill(40);
  assert.deepEqual(await held(table(), icon("a", 72)), [...rows, ...rowsAt2, 90, 180]);
  // A table that was there before the change holds nothing of the scale that it had.
  assert.deepEqual(await held(table(), icon("a", 80)), [...rowsAt2, 90, 180, 200]);
  event({ t: "displayscale", scale: 1 });
  await turn();
  assert.deepEqual(await held(), [...rows, 100]);
});
