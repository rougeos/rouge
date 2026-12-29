// The rows of another program's menu, made entries of ours.
import assert from "node:assert/strict";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";
import { formatShortcut } from "../../commands/src/notation.ts";
import { readAppMenuRows } from "../../system/src/appMenuRows.ts";

const at = (path) => fileURLToPath(new URL(path, import.meta.url));
// (Of the commands package its notation alone: the rest of it draws.)
const { outputFiles } = await build({
  entryPoints: [at("../src/app-menu-entries.ts")], bundle: true, write: false, format: "esm", platform: "node", logLevel: "silent", external: ["bun:*"],
  alias: { "@rouge-kit/commands": at("../../commands/src/notation.ts") },
});
const { appMenuEntries, appMenuRowOf } = await import(`data:text/javascript;base64,${Buffer.from(outputFiles[0].text).toString("base64")}`);

const line = (id) => ({ id, isSeparator: true });
const of = (...rows) => appMenuEntries(readAppMenuRows(rows));
const short = (entries) => entries.map((entry) => ("separator" in entry ? "-" : "group" in entry ? "#" : entry.value));

test("a row is no heading, and its value none of ours", () => {
  const [row] = of({ id: -7, title: "quit" });
  assert.deepEqual([row.value, appMenuRowOf(row.value), appMenuRowOf("quit"), appMenuRowOf("open")], ["row:-7", -7, undefined, undefined]);
});

test("lines are only between rows, and a row with no words is left out", () => {
  assert.deepEqual(short(of(line(10), { id: 1, title: "A" }, line(11), { id: 2, title: "" }, line(12), { id: 3, title: "B" }, line(13))), ["row:1", "-", "row:3"]);
  assert.deepEqual(of(line(1), line(2)), []);
});

test("a menu in it is one, and one with nothing in it cannot be pressed", () => {
  const [full, empty] = of({ id: 1, title: "Status", isMenu: true, items: [{ id: 2, title: "Away", mark: "radio", isMarked: true }] }, { id: 3, title: "Recent", isMenu: true });
  assert.deepEqual([full.submenu[0].value, full.submenu[0].isChecked, full.isDisabled], ["row:2", true, false]);
  assert.deepEqual([empty.submenu, empty.isDisabled], [undefined, true]);
});

test("a menu is drawn whatever an app says of its keys", () => {
  const keys = [["Control", "Shift", "S"], ["Control", "\u00df"], ["Control", "\u0130"], ["\ufb01"], ["Control", "XF86Nothing"], ["Hyper", "a"], ["Control", ""], ["Control", " "], ["Control", "+"], []];
  const rows = of(...keys.map((shortcut, id) => ({ id: id + 1, title: "x", shortcut })));
  assert.equal(rows.length, keys.length);
  // As a menu does it while it is drawn.
  const drawn = rows.map(({ shortcut }) => shortcut && formatShortcut(shortcut, "other"));
  assert.equal(drawn[0], "Ctrl+Shift+S");
  assert.deepEqual(drawn.slice(1, 8).filter(Boolean), []);
});
