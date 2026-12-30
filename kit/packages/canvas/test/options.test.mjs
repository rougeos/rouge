// What `kit-canvas snapshot --locale` and `--now` take and give the canvas (node/options.mjs).
import { test } from "node:test";
import assert from "node:assert/strict";
import { hasCatalog, localeEnv, parseLocales, parseNow } from "../node/options.mjs";

const AVAILABLE = ["de", "es", "fr", "it", "ko", "pt-BR", "zh-Hans"];

test("a list of languages, each written as a tag and once", () => {
  assert.deepEqual(parseLocales("de, en_GB,zh-cn,de,pseudo-long"), ["de", "en-GB", "zh-CN", "pseudo-long"]);
  for (const wrong of ["", ",", "de,not a tag"]) assert.throws(() => parseLocales(wrong), /--locale/, wrong);
});

test("a language needs a catalog of its own, English none", () => {
  for (const tag of ["en", "en-GB", "de", "de-CH", "pt-BR", "zh-CN", "pseudo-long"]) assert.ok(hasCatalog(tag, AVAILABLE), tag);
  for (const tag of ["ja", "nl", "zh-TW"]) assert.ok(!hasCatalog(tag, AVAILABLE), tag);
});

test("the words and the formats are the language's, whatever the caller's are", () => {
  const env = localeEnv("de-CH", { PATH: "/bin", LANG: "fr_FR.UTF-8", LANGUAGE: "fr", PANGO_LANGUAGE: "ja", LC_TIME: "en_US.UTF-8" });
  assert.equal(env.KIT_LANG, "de-CH");
  // LC_ALL is over LC_TIME and LANG.
  assert.equal(env.LC_ALL, "de_CH.UTF-8");
  assert.equal(env.PATH, "/bin");
  assert.equal("LANGUAGE" in env, false);
  assert.equal("PANGO_LANGUAGE" in env, false);
  assert.equal(localeEnv("pseudo-long", {}).LC_ALL, "en_US.UTF-8");
});

test("a time for the run is written as ISO 8601 writes it", () => {
  for (const text of ["2027-01-02", "2027-01-02T10:12Z", "2027-01-02T10:12:30+09:00"]) assert.equal(parseNow(text), text);
  for (const wrong of ["", "tomorrow", "1", "2027-13-02", "10:12"]) assert.throws(() => parseNow(wrong), /--now/, wrong);
});
