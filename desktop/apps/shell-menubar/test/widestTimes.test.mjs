// The times that the bar's clock takes its room from: every way the day writes one with as many figures.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { setLanguage } from "@rouge-kit/intl";
import { widestTimes } from "../src/widestTimes.ts";

const RUN = join(dirname(fileURLToPath(import.meta.url)), "../../../../kit/tests/run");
mkdirSync(RUN, { recursive: true });
const CATALOGS = mkdtempSync(join(RUN, "widest-"));
after(() => rmSync(CATALOGS, { recursive: true, force: true }));
for (const language of ["de", "ko", "zh-Hans"]) writeFileSync(join(CATALOGS, `${language}.json`), JSON.stringify({ language, isDeclared: true, messages: {} }));

/** The times for `time`, in that language and with those formats. */
const widest = (time, language, formats) => {
  for (const name of ["LC_ALL", "LC_TIME", "LANG", "KIT_LANG"]) delete process.env[name];
  process.env.LC_TIME = `${formats}.UTF-8`;
  setLanguage(language, CATALOGS);
  return [...widestTimes(time)].sort();
};
const TEN = [...Array(10).keys()];

test("a 12-hour clock: both halves of the day, and the 1 that ten, eleven and twelve all begin with", () => {
  assert.deepEqual(widest("4:09 PM", "en", "en_US"), TEN.flatMap((n) => [`${n}:${n}${n} AM`, `${n}:${n}${n} PM`]));
  assert.deepEqual(widest("12:09 PM", "en", "en_US"), TEN.flatMap((n) => [`1${n}:${n}${n} AM`, `1${n}:${n}${n} PM`]));
});

test("a 24-hour clock", () => {
  assert.deepEqual(widest("16:09", "en", "de_DE"), TEN.map((n) => `${n}${n}:${n}${n}`));
  assert.deepEqual(widest("16:09", "de", "de_DE"), TEN.map((n) => `${n}${n}:${n}${n}`));
  assert.deepEqual(widest("9:09", "de", "de_DE"), TEN.map((n) => `${n}:${n}${n}`));
});

test("in the language's own order", () => {
  assert.deepEqual(widest("오후 4:09", "ko", "ko_KR"), ["오전", "오후"].flatMap((half) => TEN.map((n) => `${half} ${n}:${n}${n}`)));
  assert.deepEqual(widest("下午4:09", "zh-Hans", "zh_TW"), ["上午", "下午"].flatMap((half) => TEN.map((n) => `${half}${n}:${n}${n}`)));
});
