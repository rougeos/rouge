// The commands in the menus that an app says it has (src/commandsOf.ts), as a flat list.
import { test } from "node:test";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const at = (path) => fileURLToPath(new URL(path, import.meta.url));
// (Of the commands package its notation alone: the rest of it draws.)
const { outputFiles } = await build({
  entryPoints: [at("../src/commandsOf.ts")], bundle: true, write: false, format: "esm", platform: "node", logLevel: "silent", external: ["bun:*"],
  alias: { "@rouge-kit/commands": at("../../../../kit/packages/commands/src/notation.ts") },
});
const { commandsOf } = await import(`data:text/javascript;base64,${Buffer.from(outputFiles[0].text).toString("base64")}`);

const MENU = { window: 12, binding: 3, run: 1 };
const row = (id, title, more = {}) =>
  ({ id, title, isSeparator: false, isDisabled: false, mark: undefined, isMarked: undefined, shortcut: undefined, isMenu: false, items: undefined, ...more });
const menu = (id, title, items, more = {}) => row(id, title, { isMenu: true, items, ...more });
const line = (id) => row(id, "", { isSeparator: true });

test("each command with its place in the menus, in their order; lines and menus are none", () => {
  const commands = commandsOf(MENU, [
    menu(1, "File", [row(2, "New"), line(3), menu(4, "Open Recent", [row(5, "One"), menu(6, "More", [row(7, "Two")])]), menu(8, "Empty", undefined)]),
    row(9, "Help"),
    menu(10, "Edit", [row(11, "")]),
  ]);
  assert.deepEqual(commands.map(({ id, name, place }) => [id, name, place]), [
    ["2", "New", ["File"]], ["5", "One", ["File", "Open Recent"]], ["7", "Two", ["File", "Open Recent", "More"]], ["9", "Help", []],
  ]);
  assert.deepEqual(new Set(commands.map((command) => command.menu)), new Set([MENU]));
});

test("what is in a menu that cannot be opened cannot run", () => {
  const commands = commandsOf(MENU, [menu(1, "A", [row(2, "One"), row(3, "Two", { isDisabled: true })]), menu(4, "B", [menu(5, "C", [row(6, "Three")])], { isDisabled: true })]);
  assert.deepEqual(commands.map(({ name, isDisabled }) => [name, isDisabled]), [["One", false], ["Two", true], ["Three", true]]);
});

test("a check or a radio mark is on, off, or none; a shortcut with no name here leaves its command", () => {
  const commands = commandsOf(MENU, [menu(1, "View", [
    row(2, "Bar", { mark: "checkmark", isMarked: true, shortcut: ["Shift", "Super", "B"] }),
    row(3, "List", { mark: "radio", isMarked: false, shortcut: ["Super", "Banana"] }),
    row(4, "Odd", { mark: "checkmark", shortcut: [] }),
    row(5, "Plain"),
  ])]);
  assert.deepEqual(commands.map(({ name, isChecked, shortcut }) => [name, isChecked, shortcut]), [
    ["Bar", true, "Shift+Meta+B"], ["List", false, undefined], ["Odd", false, undefined], ["Plain", undefined, undefined],
  ]);
});
