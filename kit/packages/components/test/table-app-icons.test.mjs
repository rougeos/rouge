// An app's icon in a table's rows (src/table.tsx, `app`; useRowAppIcons.ts): which picture each row's
// record names, what a row that names no app keeps, and which records are sent as the pictures come and
// the rows move. The reading is faked (the store has its own test, app-icons.test.mjs), and the table
// and the reconciler are bundled together, as an app is built, against a fake native host.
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
      export { Table } from "./src/table.tsx";
      export { decodeAppIcon, iconKey } from "./src/app-icons.ts";
      export { useAppIcons } from "./src/useAppIcons.ts";
      export { approvedIconPixels } from "./canvas/approvedIcons.ts";
      export { fake, Fakes, render } from "@rouge-kit/react";
      export { clock } from "@rouge-kit/icons";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "table.mjs"),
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
const { Table, Fakes, approvedIconPixels, clock, decodeAppIcon, fake, iconKey, render, useAppIcons } = await import(pathToFileURL(join(dir, "table.mjs")).href);

const iconOf = (name) => ({ folder: "/icons", file: `${name}.svg`, stamp: "1" });
const side = 32;
const square = new Uint8Array(side * side * 4).fill(255);
const disc = square.map((byte, i) => (i % 4 !== 3 || Math.hypot((Math.floor(i / 4) % side) - 15.5, Math.floor(i / 4 / side) - 15.5) < 14 ? byte : 0));
const made = (pixels) => decodeAppIcon(pixels).image;

/** What the fake reading has, by the app's name. */
const read = new Map();
const fakes = [fake(useAppIcons, (ids, icons) => ({ pictures: new Map(ids.flatMap((id) => {
  const picture = read.get(icons.get(id).file.replace(".svg", ""));
  return picture ? [[id, picture]] : [];
})) }))];

const ROWS = [
  { id: "files", app: { icon: iconOf("files") } },
  { id: "square", app: { icon: iconOf("square") } },
  { id: "disc", app: { icon: iconOf("disc") } },
  { id: "bare", app: { icon: undefined } },
  { id: "launch" },
];
const COLUMNS = [{ id: "name", title: "Name", value: (r) => r.id, icon: () => clock, app: (r) => r.app }];

const Rendered = ({ tell }) => { useEffect(tell); return null; };
const sent = async (rows) => {
  await new Promise((tell) => render(h(Fakes, { fakes }, h(Table, { label: "Apps", rows, rowKey: (r) => r.id, columns: COLUMNS }), h(Rendered, { tell: () => tell() }))));
  await new Promise((r) => setImmediate(r));
  return batches.splice(0).flatMap((b) => b.ops).filter((o) => o[0] === "rd").flatMap((o) => o[4]);
};
/** How a record's row is drawn: the fields that say it. */
const drawn = (record) => [record.key, ["square", "cut", "whole", "plate"].filter((k) => record[k] !== undefined).join(), record.g0 ? "sign" : ""];

test("a row draws its app's icon by its shape, the plate while it has none, and its own sign where it names no app", async () => {
  assert.deepEqual((await sent(ROWS)).map(drawn), [["files", "plate", ""], ["square", "plate", ""], ["disc", "plate", ""], ["bare", "plate", ""], ["launch", "", "sign"]]);

  // One is read: its row alone is sent.
  read.set("square", made({ width: side, height: side, rgba: square }));
  assert.deepEqual((await sent([...ROWS])).map(drawn), [["square", "square", ""]]);

  // Sorted while others are still being read: each record keeps its own.
  read.set("files", made(approvedIconPixels("Files", 128)));
  read.set("disc", made({ width: side, height: side, rgba: disc }));
  const sorted = await sent([...ROWS].reverse());
  const byKey = new Map(sorted.map((record) => [record.key, record]));
  assert.deepEqual(drawn(byKey.get("files")), ["files", "cut", ""]);
  assert.deepEqual(drawn(byKey.get("disc")), ["disc", "whole", ""]);
  assert.notDeepEqual(byKey.get("files").cut, byKey.get("disc").whole);

  // Nothing new: nothing is sent.
  assert.deepEqual(await sent([...ROWS].reverse()), []);
});
