// What a sidebar's rows name their actions (src/sidebar.tsx, T2038), read from the records it sends.
// The sidebar and the reconciler are bundled together, against a fake native host, as in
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
// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { Sidebar } from "./src/sidebar.tsx";
      export { render } from "@rouge-kit/react";
      export { msg, setLanguage } from "@rouge-kit/intl";
      export { file } from "@rouge-kit/icons";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "sidebar.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});

const batches = [];
// Every batch, kept: the records are taken out of `batches` as they are read.
batches.sentSoFar = [];
globalThis.__kitHost = {
  connect() {},
  apply(batch) { batches.push(JSON.parse(batch)); batches.sentSoFar.push(JSON.parse(batch)); },
  request() { return "null"; },
  dropBytes() {},
};
const { Sidebar, render, msg, setLanguage, file } = await import(pathToFileURL(join(dir, "sidebar.mjs")).href);

/** Beside the sidebar: tells that the render it is part of is on screen. */
const Rendered = ({ tell }) => { useEffect(tell); return null; };

/** A sidebar of disks that share one action: each call renders it and gives the records that sends.
 *  The action and its function are made anew at each call, as an app writes them in place. */
let sidebars = 0;
const sidebar = () => {
  const key = ++sidebars;
  return async (names, items = Object.entries(names).map(([id, label]) => ({ id, label, icon: file }))) => {
    const actions = [{ id: "eject", icon: file, label: (item) => msg("eject", "Eject {$label}", { label: item.label }) }];
    const props = { key, label: "Disks", sections: [{ id: "disks", items }], actions, actionsShown: "always" };
    await new Promise((tell) => render(h(Fragment, null, h(Sidebar, props), h(Rendered, { tell: () => tell() }))));
    await new Promise((r) => setImmediate(r));
    return batches.splice(0).flatMap((b) => b.ops).filter((o) => o[0] === "rd").flatMap((o) => o[4]);
  };
};
const named = (records) => records.map((r) => [r.key, r.actionName0]);

test("each row names the shared action, and nothing is sent again when no text changed", async () => {
  const sent = sidebar();
  const disks = { ssd: "Field SSD", usb: "USB Drive" };
  assert.deepEqual(named(await sent(disks)), [["ssd", "Eject Field SSD"], ["usb", "Eject USB Drive"]]);
  assert.deepEqual(await sent(disks), []);
});

test("a renamed row sends its new name, under the same id", async () => {
  const sent = sidebar();
  await sent({ ssd: "Field SSD", usb: "USB Drive" });
  assert.deepEqual(named(await sent({ ssd: "Field SSD", usb: "Archive" })), [["usb", "Eject Archive"]]);
});

test("two rows under one label are told apart by what their badges say, in the row's name and its disclosure's", async () => {
  const child = [{ id: "c", label: "Media" }];
  const row = (id, extra) => ({ id, label: "Atlas 7", children: child, ...extra });
  const records = await sidebar()({}, [
    row("one", { badge: 1, badgeLabel: "Disk 1" }),
    row("two", { badge: 0, badgeLabel: msg("disk", "Disk 2") }),
    row("counted", { badge: 3 }),
    row("unbadged", { badgeLabel: "Disk 4" }),
  ]);
  assert.deepEqual(records.map((r) => [r.key, r.label, r.name, r.disclose, r.badge]), [
    ["one", "Atlas 7", "Atlas 7, Disk 1", "Expand Atlas 7, Disk 1", "1"],
    ["two", "Atlas 7", "Atlas 7, Disk 2", "Expand Atlas 7, Disk 2", "0"],
    ["counted", "Atlas 7", "Atlas 7", "Expand Atlas 7", "3"],
    ["unbadged", "Atlas 7", "Atlas 7", "Expand Atlas 7", ""],
  ]);
});

test("rows made anew in another language send their new names", async () => {
  const sent = sidebar();
  await sent({ usb: "USB Drive" });
  setLanguage("pseudo-long");
  try {
    const [record] = await sent({ usb: "USB Drive" });
    assert.ok(record.actionName0.startsWith("⟦"), record.actionName0);
  } finally {
    setLanguage("en");
  }
});

test("an action at work takes no press, keeps its name, and comes back", async () => {
  const sent = sidebar();
  const row = (busyAction) => [{ id: "usb", label: "USB Drive", icon: file, busyAction }];
  const before = batches.sentSoFar.length;
  const [idle] = await sent({}, row(undefined));
  // The nodes each of the row's two buttons is made from: the one shown when the action can be
  // pressed, and the one shown while it is at work.
  const nodes = (node) => node && typeof node === "object"
    ? [node, ...Object.values(node).flatMap(nodes)] : [];
  const shownBy = (field) => nodes(batches.sentSoFar.slice(before)).find((node) => node.bind?.shown?.f === field);
  // The button at work is inside a box that takes the press it does not (T2926).
  const atWork = nodes(shownBy("hasBusy0")).find((node) => node.props?.disabled);
  assert.equal(atWork.props.focusable, false);
  assert.deepEqual(atWork.bind.label, shownBy("hasAction0").bind.label);

  const state = (record) => [record.hasAction0, record.hasBusy0, record.actionName0];
  assert.deepEqual(state(idle), [true, false, "Eject USB Drive"]);
  const [busy] = await sent({}, row("eject"));
  assert.deepEqual(state(busy), [false, true, "Eject USB Drive"]);
  const [after] = await sent({}, row(undefined));
  assert.deepEqual(state(after), [true, false, "Eject USB Drive"]);
});
