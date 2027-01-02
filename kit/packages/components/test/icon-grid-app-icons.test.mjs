// An app as an item of the icon grid (src/iconGrid.tsx, `app`, `isAbsent`, `description`; T3248):
// what each item's record says, that the app wins over a picture and a drawing, and that a grid with
// none of the three sends nothing for them. The reading is faked (the store has its own test,
// app-icons.test.mjs), and the grid and the reconciler are bundled together, as an app is built,
// against a fake native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useEffect } from "react";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

const pkg = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { IconGrid } from "./src/iconGrid.tsx";
      export { Preview } from "./src/preview.tsx";
      export { decodeAppIcon } from "./src/app-icons.ts";
      export { useAppIcons } from "./src/useAppIcons.ts";
      export { approvedIconPixels } from "./canvas/approvedIcons.ts";
      export { decodedImage, fake, Fakes, render } from "@rouge-kit/react";
      export { file } from "@rouge-kit/icons";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "grid.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});

const batches = [];
let puts = 0;
globalThis.__kitHost = {
  connect() {},
  apply(batch) { batches.push(JSON.parse(batch)); },
  request() { return "null"; },
  dropBytes() {},
  putPixels() { return { id: ++puts, release() {} }; },
};
const { IconGrid, Preview, Fakes, approvedIconPixels, decodeAppIcon, decodedImage, fake, file, render, useAppIcons } = await import(pathToFileURL(join(dir, "grid.mjs")).href);

/** What the fake reading has, by the app's name. */
const read = new Map();
const fakes = [fake(useAppIcons, (ids, icons) => ({ pictures: new Map(ids.flatMap((id) => {
  const picture = read.get(icons.get(id).file.replace(".svg", ""));
  return picture ? [[id, picture]] : [];
})) }))];

const Rendered = ({ tell }) => { useEffect(tell); return null; };
const ops = [];
let grids = 0;
/** A grid of the test's own: each call renders it and gives the records that sends. */
const grid = () => {
  const key = ++grids;
  return async (items, props) => {
    await new Promise((tell) => render(h(Fakes, { fakes }, h(Preview, null, h(IconGrid, { key, label: "Apps", items, itemKey: (a) => a.id, title: (a) => a.id, icon: () => file, testID: "g", ...props })), h(Rendered, { tell: () => tell() }))));
    await new Promise((r) => setImmediate(r));
    const now = batches.splice(0).flatMap((b) => b.ops);
    ops.push(...now);
    return now.filter((o) => o[0] === "rd").flatMap((o) => o[4]);
  };
};
const SHAPES = ["square", "cut", "whole", "plate"];
/** How a record's item is drawn: the fields that say it. */
const drawn = (record) => [record.key, SHAPES.filter((k) => record[k] !== undefined).join(), record.glyph ? "sign" : "", record.picture ? "picture" : ""];

const iconOf = (name) => ({ folder: "/icons", file: `${name}.svg`, stamp: "1" });
const appOf = (a) => a.app;
const isAbsent = (a) => !!a.isGone;
const description = (a) => a.said;

test("an item draws its app's icon or the plate, the app wins over a picture, and one that names no app keeps its own", async () => {
  const thumbnail = decodedImage({ width: 2, height: 2, rgba: new Uint8Array(16).fill(255) }).image;
  const items = [{ id: "files", app: { icon: iconOf("files") } }, { id: "bare", app: { icon: undefined } }, { id: "document" }];
  const sent = grid();
  const props = { app: appOf, picture: () => thumbnail };
  assert.deepEqual((await sent(items, props)).map(drawn), [["files", "plate", "", ""], ["bare", "plate", "", ""], ["document", "", "sign", "picture"]]);

  // Its icon is read: that item alone is sent.
  read.set("files", decodeAppIcon(approvedIconPixels("Files", 128)).image);
  assert.deepEqual((await sent([...items], props)).map(drawn), [["files", "cut", "", ""]]);
});

test("an absent app's icon is dimmed and its name paler, selected or not, and a disabled one is drawn as that alone", async () => {
  ops.length = 0;
  const items = [{ id: "here" }, { id: "gone", isGone: true }, { id: "picked", isGone: true }, { id: "off", isGone: true }].map((a) => ({ ...a, app: { icon: undefined } }));
  const records = await grid()(items, { app: appOf, isAbsent, isDisabled: (a) => a.id === "off", selected: ["picked"], forceState: ["focus"] });
  assert.deepEqual(records.map((r) => [r.key, r.presence]), [["here", "there"], ["gone", "absent"], ["picked", "absent-accent"], ["off", "there"]]);
  // The icon's view is at half strength where the item is not "there".
  const views = [];
  const walk = (node) => {
    if (node && typeof node === "object") {
      if (JSON.stringify(node.bind?.id ?? "").includes("-app")) views.push(node);
      Object.values(node).forEach(walk);
    }
  };
  walk(ops);
  assert.deepEqual(views.map((view) => view.bind.shown.f), ["plate", "square", "cut", "whole"]);
  for (const view of views) {
    assert.match(JSON.stringify(view.styles[0].by), /presence/);
    assert.equal(view.styles[0].cases.true.opacity, 0.5);
  }
});

test("an item's description is sent for the items that have one, and follows a change of the item", async () => {
  const here = { id: "here" }, gone = { id: "gone", said: "Uninstalled, data kept" };
  const sent = grid();
  const said = (records) => records.map((r) => [r.key, r.description]);
  assert.deepEqual(said(await sent([here, gone], { description })), [["here", undefined], ["gone", "Uninstalled, data kept"]]);
  assert.deepEqual(said(await sent([here, { id: "gone", said: "Installing" }], { description })), [["gone", "Installing"]]);
  assert.deepEqual(said(await sent([here, { id: "gone" }], { description })), [["gone", undefined]]);
});

test("a grid with no app, isAbsent or description has nothing of them in its records or its template", async () => {
  ops.length = 0;
  const records = await grid()([{ id: "a", isGone: true, said: "x", app: { icon: undefined } }], {});
  assert.deepEqual(Object.keys(records[0]).filter((k) => [...SHAPES, "presence", "description"].includes(k)), []);
  assert.doesNotMatch(JSON.stringify(ops), /"(presence|description|plate)"|-app/);
});
