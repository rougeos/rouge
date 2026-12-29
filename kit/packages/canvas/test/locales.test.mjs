// What `kit-canvas snapshot --locale` takes and what it gives the canvas (node/locales.mjs).
import { test } from "node:test";
import assert from "node:assert/strict";
import { hasCatalog, localeEnv, parseLocales } from "../node/locales.mjs";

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
