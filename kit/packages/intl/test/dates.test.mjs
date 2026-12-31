// Dates and times (src/dates.ts): the words of the app's language, the region and clock of the
// person's formats.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { formatDate, formatTime, setLanguage } from "../src/index.ts";

const RUN = join(dirname(fileURLToPath(import.meta.url)), "../../../tests/run");
mkdirSync(RUN, { recursive: true });
const CATALOGS = mkdtempSync(join(RUN, "dates-"));
after(() => rmSync(CATALOGS, { recursive: true, force: true }));
for (const language of ["de", "fr", "es", "pt-BR", "it", "zh-CN", "ko"]) writeFileSync(join(CATALOGS, `${language}.json`), JSON.stringify({ language, isDeclared: true, messages: {} }));

const AT = new Date(Date.UTC(2026, 0, 15, 16, 40));
const DAY = { weekday: "short", month: "short", day: "numeric" };

/** The date and the time with these variables and no others, in the app's `language`. */
const written = (language, env) => {
  for (const name of ["LC_ALL", "LC_TIME", "LANG", "KIT_LANG"]) delete process.env[name];
  Object.assign(process.env, env);
  setLanguage(language, CATALOGS);
  return [formatDate(AT, DAY, "UTC"), formatTime(AT, "UTC")];
};

test("English is written as the desktop wrote it", () => {
  for (const env of [{}, { LANG: "C.UTF-8" }, { LANG: "en_US.UTF-8" }]) {
    assert.deepEqual(written("en", env), ["Thu Jan 15", "4:40 PM"], JSON.stringify(env));
  }
});

test("the region and the clock follow the formats, not the language", () => {
  assert.deepEqual(written("en", { LANG: "en_US.UTF-8", LC_TIME: "de_DE.UTF-8" }), ["Thu 15 Jan", "16:40"]);
  assert.deepEqual(written("en", { LANG: "de_DE.UTF-8", LC_TIME: "en_US.UTF-8" }), ["Thu Jan 15", "4:40 PM"]);
  assert.deepEqual(written("en", { LC_ALL: "de_DE.UTF-8", LC_TIME: "en_US.UTF-8" }), ["Thu 15 Jan", "16:40"]);
  assert.equal(written("de", { LC_TIME: "en_US.UTF-8" })[1], "4:40 PM");
  // Korean has a 12-hour clock of its own: German formats give it the 24-hour one.
  assert.equal(written("ko", { LC_TIME: "de_DE.UTF-8" })[1], "16:40");
});

test("the words are the app's language", () => {
  assert.deepEqual(written("de", { LANG: "de_DE.UTF-8" }), ["Do., 15. Jan.", "16:40"]);
  assert.deepEqual(written("ko", {}), ["1월 15일 (목)", "오후 4:40"]);
});

// The first release's languages (D262), each with and without a year and a weekday.
const DATES = {
  en: ["December 23", "December 23, 2026", "Wed Dec 23", "Wed Dec 23, 2026"],
  de: ["23. Dezember", "23. Dezember 2026", "Mi., 23. Dez.", "Mi., 23. Dez. 2026"],
  fr: ["23 décembre", "23 décembre 2026", "mer. 23 déc.", "mer. 23 déc. 2026"],
  es: ["23 de diciembre", "23 de diciembre de 2026", "mié, 23 dic", "mié, 23 dic 2026"],
  "pt-BR": ["23 de dezembro", "23 de dezembro de 2026", "qua., 23 de dez.", "qua., 23 de dez. de 2026"],
  it: ["23 dicembre", "23 dicembre 2026", "mer 23 dic", "mer 23 dic 2026"],
  "zh-CN": ["12月23日", "2026年12月23日", "12月23日周三", "2026年12月23日周三"],
  ko: ["12월 23일", "2026년 12월 23일", "12월 23일 (수)", "2026년 12월 23일 (수)"],
};
const SHAPES = [
  { month: "long", day: "numeric" },
  { month: "long", day: "numeric", year: "numeric" },
  { weekday: "short", month: "short", day: "numeric" },
  { weekday: "short", month: "short", day: "numeric", year: "numeric" },
];
const dated = (language, env) => {
  written(language, env);
  return SHAPES.map(parts => formatDate(new Date(Date.UTC(2026, 11, 23, 12)), parts, "UTC"));
};

test("a date with a year, in each language of the first release", () => {
  for (const [language, expected] of Object.entries(DATES)) assert.deepEqual(dated(language, {}), expected, language);
});

test("an English date with a year keeps the comma before it, and no other", () => {
  const long = { weekday: "long", month: "long", day: "numeric", year: "numeric" };
  written("en", { LANG: "en_US.UTF-8" });
  assert.equal(formatDate(AT, long, "UTC"), "Thursday January 15, 2026");
  assert.equal(formatDate(AT, { month: "short", day: "numeric", year: "numeric" }, "UTC"), "Jan 15, 2026");
  assert.equal(formatDate(AT, { month: "long", year: "numeric" }, "UTC"), "January 2026");
  // British English writes none before a year.
  written("en", { LANG: "en_GB.UTF-8" });
  assert.equal(formatDate(AT, long, "UTC"), "Thursday 15 January 2026");
  assert.equal(formatDate(AT, { month: "short", day: "numeric", year: "numeric" }, "UTC"), "15 Jan 2026");
});

