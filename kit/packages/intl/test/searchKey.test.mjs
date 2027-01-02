// The form a search compares text in (src/searchKey.ts).
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { searchKey, setLanguage } from "../src/index.ts";

const RUN = join(dirname(fileURLToPath(import.meta.url)), "../../../tests/run");
mkdirSync(RUN, { recursive: true });
const CATALOGS = mkdtempSync(join(RUN, "fold-"));
after(() => rmSync(CATALOGS, { recursive: true, force: true }));
writeFileSync(join(CATALOGS, "tr.json"), JSON.stringify({ language: "tr", isDeclared: true, messages: {} }));

test("accents stored apart and composed are one text, and stay significant", () => {
  const composed = "R\u00e9sum\u00e9 \u00c5ngstr\u00f6m";
  assert.equal(searchKey(composed.normalize("NFD")), searchKey(composed));
  assert.equal(searchKey(composed.normalize("NFD")), "r\u00e9sum\u00e9 \u00e5ngstr\u00f6m");
  assert.ok(!searchKey(composed).includes(searchKey("resume")));
});

test("case follows the app's language, as it is now, or the one asked for", () => {
  assert.equal(searchKey("I"), "i");
  assert.equal(searchKey("I", "tr"), "\u0131");
  setLanguage("tr", CATALOGS);
  assert.equal(searchKey("I"), "\u0131");
  assert.equal(searchKey("I\u0307"), "i", "a dotted capital stored apart");
  setLanguage("en");
  assert.equal(searchKey("I"), "i");
});
