// The menu of an app's icon: the app's rows made ours, and the bar's own section after them.
import assert from "node:assert/strict";
import { test } from "node:test";
import { appRowOf, appStatusMenu } from "../src/appStatusMenu.ts";

const line = { id: 0, isSeparator: true };
const menu = (app, more) => appStatusMenu("Harbor Chat", { app, hasWindow: false, hasQuitFailed: false, ...more });
const menuOf = (...rows) => menu({ kind: "rows", rows });
const short = (entries) => entries.map((entry) => ("separator" in entry ? "-" : "group" in entry ? `# ${entry.group}` : entry.value));
const OWN = ["# Harbor Chat", "open", "quit"];

test("the bar's own section is there whatever the app says", () => {
  assert.deepEqual(short(menu({ kind: "none" })), OWN);
  assert.deepEqual(short(menuOf()), OWN);
  assert.deepEqual(short(menuOf(line, line)), OWN);
  assert.deepEqual(short(menu({ kind: "silent" })), ["silent", "-", ...OWN]);
  const many = menuOf(...Array.from({ length: 2000 }, (_, id) => ({ id, title: `${id}` })));
  assert.deepEqual(short(many).slice(-3), OWN);
  assert.equal(many.length, 60 + 1 + 3);
});

test("one with a window is quit by force, and the heading says that one goes on", () => {
  const forced = menu({ kind: "none" }, { hasWindow: true });
  assert.deepEqual([short(forced), forced.at(-1).isDestructive], [["# Harbor Chat", "open", "quitByForce"], true]);
  assert.deepEqual(short(menu({ kind: "none" }, { hasQuitFailed: true })), ["# Harbor Chat could not quit", "open", "quit"]);
});

test("an app's rows are no headings and cannot be taken for the bar's own", () => {
  const [row] = menuOf({ id: 7, title: "quit" });
  assert.deepEqual([row.value, appRowOf(row.value), appRowOf("quit"), appRowOf("open")], ["row:7", 7, undefined, undefined]);
});

test("lines are only between rows, and a row with no words is left out", () => {
  const rows = [line, { id: 1, title: "A" }, line, { id: 2, title: "" }, line, { id: 3, title: "B" }, line];
  assert.deepEqual(short(menuOf(...rows)), ["row:1", "-", "row:3", "-", ...OWN]);
});

test("a menu in it is one, and one with nothing in it cannot be pressed", () => {
  const [full, empty] = menuOf({ id: 1, title: "Status", isMenu: true, items: [{ id: 2, title: "Away", isMarked: true }] }, { id: 3, title: "Recent", isMenu: true });
  assert.deepEqual([full.submenu[0].value, full.submenu[0].isChecked, full.isDisabled], ["row:2", true, false]);
  assert.deepEqual([empty.submenu, empty.isDisabled], [undefined, true]);
});
