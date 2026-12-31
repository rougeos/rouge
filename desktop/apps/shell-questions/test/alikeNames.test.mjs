// Which names in one list are shown with their ids (alikeNames.ts).
//
//     node --test ../desktop/apps/shell-questions/test/alikeNames.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { alikeNames } from "../src/alikeNames.ts";

const shown = (...names) => [...alikeNames(names)];

test("names of different apps stand without ids", () => {
  for (const names of [
    ["Files", "Fields"],
    ["Photo Studio", "Photo Studio Beta"],
    ["Überweisung", "Übersetzer", "Größe"],
    ["카메라", "캘린더"],
    ["Почта", "Погода", "Заметки"],
    ["Χάρτες", "Καιρός"],
    ["メール", "音楽プレーヤー"],
  ]) {
    assert.deepEqual(shown(...names), names.map(() => false), names.join(", "));
  }
});

test("names that read the same are shown with ids", () => {
  for (const names of [
    ["Photo Studio", "Photo Studio"],
    ["Photo Studio", "photo-studio"],
    ["Photo Studio", "PhotoStudio."],
    ["Mail", "Mai1"],
    ["Notes", "N0tes"],
    ["Cafe", "Café"],
    // Wholly in Cyrillic, and read as the Latin one.
    ["Capa", "Сара"],
    // The same as far as a row is sure to show.
    ["An Example Application for Pictures", "An Example Application for Music"],
  ]) {
    assert.deepEqual(shown(...names), [true, true], names.join(", "));
  }
  assert.deepEqual(shown("Mail", "Notes", "MAIL"), [true, false, true]);
});

test("a name with two alphabets in one word is shown with its id", () => {
  assert.deepEqual(shown("Pаint", "Maps"), [true, false]);
  assert.deepEqual(shown("Paint Почта"), [false]);
});
