// What a typed text finds in the launcher, and in which order (src/rankApps.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { MOST_FOUND, foldApps, rankApps } from "../src/rankApps.ts";

const APPS = ["Files", "Settings", "Task Manager", "Tasks", "Éditeur de texte", "Office Files", "Profiles", "Παιχνίδια", "日本語入力", "V8 Studio Code"];
const find = (text, names = APPS) => rankApps(foldApps(names.map((name) => ({ id: name, name, icon: undefined }))), text).map((app) => app.name);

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

test("an app's other words find it from their start, after every name", () => {
  const apps = [{ id: "f", name: "Feedback", icon: undefined, keywords: ["report", "bug"] }, { id: "d", name: "Debugger", icon: undefined }];
  const ids = text => rankApps(foldApps(apps), text).map(app => app.id);
  assert.deepEqual(ids("rep"), ["f"]);
  assert.deepEqual(ids("bug"), ["d", "f"]);
  assert.deepEqual(ids("port"), []);
});

test("of those found the same way, the list's order; and no more than a choice", () => {
  const names = Array.from({ length: 20 }, (_, i) => `App ${20 - i}`);
  assert.deepEqual(find("app", names), names.slice(0, MOST_FOUND));
  assert.deepEqual(find("nothing"), []);
});
