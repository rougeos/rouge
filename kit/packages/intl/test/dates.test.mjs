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
for (const language of ["de", "ko"]) writeFileSync(join(CATALOGS, `${language}.json`), JSON.stringify({ language, isDeclared: true, messages: {} }));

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
