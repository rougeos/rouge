// What a typed text finds in the launcher, and in which order (src/rankNames.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { filterNames, foldNames, rankBoth, rankNames } from "../src/rankNames.ts";

const APPS = ["Files", "Settings", "Task Manager", "Tasks", "Éditeur de texte", "Office Files", "Profiles", "Παιχνίδια", "日本語入力", "V8 Studio Code"];
const MOST = 8;
const find = (text, names = APPS) => rankNames(foldNames(names.map((name) => ({ name }))), text, MOST).map((app) => app.name);

test("the name's start, a word's start, the first letters, then anywhere", () => {
  assert.deepEqual(find("files"), ["Files", "Office Files", "Profiles"]);
  assert.deepEqual(find("task"), ["Task Manager", "Tasks"]);
  assert.deepEqual(find("tasks"), ["Tasks"]);
  assert.deepEqual(find("man"), ["Task Manager"]);
  assert.deepEqual(find("tm"), ["Task Manager"]);
  assert.deepEqual(find("vsc"), ["V8 Studio Code"]);
});

test("one letter finds only what starts with it", () => {
  assert.deepEqual(find("f"), ["Files", "Office Files"]);
  assert.deepEqual(find("e"), ["Éditeur de texte"]);
});

test("neither case, accents nor the space around count, in any script", () => {
  assert.deepEqual(find("  EDITEUR "), ["Éditeur de texte"]);
  assert.deepEqual(find("éd"), ["Éditeur de texte"]);
  assert.deepEqual(find("παιχνιδια"), ["Παιχνίδια"]);
  assert.deepEqual(find("日本"), ["日本語入力"]);
});

test("of those found the same way, the list's order; and no more than a choice", () => {
  const names = Array.from({ length: 20 }, (_, i) => `App ${20 - i}`);
  assert.deepEqual(find("app", names), names.slice(0, MOST));
  assert.deepEqual(find("nothing"), []);
});

test("a list that keeps its order: every one that is found, the first ones first", () => {
  const names = foldNames(["Close Window", "New Window", "Open", "Window"].map((name) => ({ name })));
  assert.deepEqual(filterNames(names, "win").map((c) => c.name), ["Close Window", "New Window", "Window"]);
  assert.deepEqual(filterNames(names, "").map((c) => c.name), ["Close Window", "New Window", "Open", "Window"]);
});

test("apps and commands together: a few commands beside many apps, never in the place of an app that starts with the text", () => {
  const both = (text, apps, commands, rows) => rankBoth(...[apps, commands].map((names) => foldNames(names.map((name) => ({ name })))), text, rows).map((all) => all.map(({ name }) => name));
  const many = (word, n) => Array.from({ length: n }, (_, i) => `${word} ${i}`);
  const commands = many("New Tab", 9);
  // Eight that start with it: they are all there, and the commands take what is left.
  assert.deepEqual(both("ne", many("Net", 9), commands, 11), [many("Net", 8), commands.slice(0, 3)]);
  assert.deepEqual(both("ne", many("Net", 9), commands, 9), [many("Net", 8), commands.slice(0, 1)]);
  assert.deepEqual(both("ne", many("Net", 9), commands, 7), [many("Net", 7), []]);
  // Those that have it elsewhere make room for four commands.
  assert.deepEqual(both("ne", [...many("My Net", 9), "Nest"], commands, 11), [["Nest", ...many("My Net", 6)], commands.slice(0, 4)]);
  assert.deepEqual(both("ne", many("Net", 2), commands, 11), [many("Net", 2), commands.slice(0, 4)]);
  assert.deepEqual(both("ne", many("Net", 9), [], 11), [many("Net", 8), []]);
});
