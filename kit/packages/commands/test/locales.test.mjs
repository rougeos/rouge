// Every command the library declares has its title in every language the package ships (T3165): a
// text without a translation is drawn in English where the app had it translated before.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import * as library from "../src/standard.ts";

const FOLDER = new URL("../locales/", import.meta.url);
const TITLES = [...new Set(Object.values(library).filter(value => value?.id && value.title).map(value => String(value.title)))];

for (const file of readdirSync(FOLDER)) {
  test(`${file} has every command's title`, () => {
    const { messages } = JSON.parse(readFileSync(new URL(file, FOLDER), "utf8"));
    const translated = new Set(Object.values(messages).filter(message => message.translation).map(message => message.source));
    assert.ok(TITLES.length > 20);
    assert.deepEqual(TITLES.filter(title => !translated.has(title)), []);
  });
}
