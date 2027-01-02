// The translations an app starts with (src/catalog.ts): which language is chosen, and that a file
// from anyone, whatever is wrong with it, gives English and the app goes on.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { loadCatalog, matchLanguage, wantedLanguages } from "../src/catalog.ts";
import { msg, onLanguageChange, setLanguage, textEngineTag, useLocale } from "../src/index.ts";

// Under kit's own tests/run, not the system's temporary folder.
const RUN = join(dirname(fileURLToPath(import.meta.url)), "../../../tests/run");
(await import("node:fs")).mkdirSync(RUN, { recursive: true });
const ROOT = mkdtempSync(join(RUN, "catalog-"));
after(() => rmSync(ROOT, { recursive: true, force: true }));

let count = 0;
/** A folder of catalogs: each language's file as `text`, or the compiled form of its messages. */
const folder = (files) => {
  const dir = mkdtempSync(join(ROOT, `${++count}-`));
  for (const [language, content] of Object.entries(files)) {
    writeFileSync(join(dir, `${language}.json`), typeof content === "string" ? content : JSON.stringify({ language, isDeclared: true, ...content }));
  }
  return dir;
};
const ITEMS = ".input {$count :integer}\n.match $count\none {{{$count} item}}\n* {{{$count} items}}";
const items = (count) => msg("items", ITEMS, { count });
const hello = () => msg("hello", "Hello {$name}", { name: "Ada" });

test("the session's languages, as gettext reads them; KIT_LANG before them", () => {
  assert.deepEqual(wantedLanguages({ LANG: "fr_CH.UTF-8" }), { languages: ["fr-CH"], isAsked: false });
  assert.deepEqual(wantedLanguages({ LANG: "fr_CH.UTF-8", LANGUAGE: "de:ko_KR" }).languages, ["de", "ko-KR"]);
  assert.deepEqual(wantedLanguages({ LANG: "en_US.UTF-8", LC_MESSAGES: "de_DE" }).languages, ["de-DE"]);
  assert.deepEqual(wantedLanguages({ LC_ALL: "ko_KR.UTF-8", LC_MESSAGES: "de_DE" }).languages, ["ko-KR"]);
  for (const LANG of ["C", "C.UTF-8", "POSIX", ""]) assert.deepEqual(wantedLanguages({ LANG, LANGUAGE: "de" }).languages, [], LANG);
  assert.deepEqual(wantedLanguages({ LANG: "de_DE", PANGO_LANGUAGE: "en:ja" }).languages, ["de-DE"], "that list is not for the words");
  assert.deepEqual(wantedLanguages({ LANG: "de_DE", KIT_LANG: "ko" }), { languages: ["ko"], isAsked: true });
  assert.deepEqual(wantedLanguages({ KIT_LANG: "not a language" }).languages, []);
});

test("a language finds its file in its own script only", () => {
  assert.equal(matchLanguage("fr-CH", ["de", "fr"]), "fr");
  assert.equal(matchLanguage("fr-CH", ["fr", "fr-CH"]), "fr-CH");
  assert.equal(matchLanguage("pt-BR", ["pt-PT", "pt"]), "pt");
  assert.equal(matchLanguage("zh-TW", ["zh"]), undefined);
  assert.equal(matchLanguage("zh-HK", ["zh", "zh-Hant"]), "zh-Hant");
  assert.equal(matchLanguage("zh-CN", ["zh", "zh-Hant"]), "zh");
});

test("the session's language picks only from the declared ones; KIT_LANG from any", () => {
  const dir = folder({ de: { messages: {} }, ko: { isDeclared: false, messages: {} } });
  assert.equal(loadCatalog(dir, { LANG: "de_AT.UTF-8" })?.language, "de-AT");
  assert.equal(loadCatalog(dir, { LANG: "ko_KR.UTF-8" }), undefined);
  assert.equal(loadCatalog(dir, { LANG: "ko_KR.UTF-8", LANGUAGE: "ko:de" })?.language, "de");
  assert.equal(loadCatalog(dir, { KIT_LANG: "ko" })?.language, "ko");
  assert.equal(loadCatalog(dir, { LANG: "de_DE", LANGUAGE: "en:de" }), undefined, "English is wanted first");
  assert.equal(loadCatalog(join(dir, "nothing"), { LANG: "de_DE" }), undefined);
});

test("a translation, in its language's plurals and numbers", () => {
  const dir = folder({
    de: { messages: { items: ".input {$count :integer}\n.match $count\none {{{$count} Objekt}}\n* {{{$count} Objekte}}" } },
    ko: { messages: { items: ".input {$count :integer}\n.match $count\n* {{항목 {$count}개}}" } },
  });
  setLanguage("de", dir);
  assert.equal(String(items(1)), "1 Objekt");
  assert.equal(String(items(1234)), "1.234 Objekte");
  assert.equal(String(hello()), "Hello Ada", "no translation: English");
  assert.equal(useLocale().language, "de");
  setLanguage("ko", dir);
  assert.equal(String(items(1)), "항목 1개");
  setLanguage("en", dir);
  assert.equal(String(items(1234)), "1,234 items");
});

test("a bad entry shows English and the next one is still translated", () => {
  const bad = {
    "no string": 42,
    "a list": ["Hallo"],
    "not a message": "Hallo {$name",
    "a value the English has not": "Hallo {$password}",
    "a name of every object's": "Hallo {$toString}",
    "a tag the English has not": "{#link}Hallo{/link} {$name}",
    "huge": "a".repeat(100_000),
    "deep": `${"{#b}".repeat(2000)}x${"{/b}".repeat(2000)}`,
  };
  for (const [what, text] of Object.entries(bad)) {
    const dir = folder({ de: { messages: { hello: text, items: "Objekte" } } });
    setLanguage("en", dir);
    setLanguage("de", dir);
    assert.equal(String(hello()), "Hello Ada", what);
    assert.equal(String(items(2)), "Objekte", what);
  }
});

test("an id called __proto__ is a text like any other", () => {
  const dir = folder({ de: '{"isDeclared":true,"messages":{"__proto__":"Hallo"}}' });
  setLanguage("en", dir);
  setLanguage("de", dir);
  assert.equal(String(msg("__proto__", "Hello")), "Hallo");
  assert.equal(String(msg("constructor", "Built")), "Built");
  assert.equal({}.isDeclared, undefined);
});

test("a bad file is said once and the text is English", () => {
  const bad = {
    "not JSON": "{",
    "nothing": "null",
    "a list": "[1]",
    "no messages": "{}",
    "too deep to read": `${"[".repeat(3_000_000)}`,
    "too large": `{"messages":{"a":"${"a".repeat(5 * 1024 * 1024)}"}}`,
  };
  const said = [];
  const error = console.error;
  console.error = (line) => said.push(line);
  try {
    for (const [what, text] of Object.entries(bad)) {
      const dir = folder({ de: text });
      assert.equal(loadCatalog(dir, { KIT_LANG: "de" }), undefined, what);
    }
  } finally {
    console.error = error;
  }
  assert.equal(said.length, Object.keys(bad).length);
});

test("the text engine is told the person's Japanese, Chinese or Korean when the app is in none", () => {
  const dir = folder({ de: { messages: {} }, ko: { messages: {} } });
  const kept = Object.fromEntries(["LANG", "LANGUAGE", "LC_ALL", "LC_MESSAGES", "PANGO_LANGUAGE", "KIT_LANG"].map((k) => [k, process.env[k]]));
  const sent = [];
  const stop = onLanguageChange(() => sent.push(textEngineTag()));
  /** The tag of an app asked for `language` (one without a file is in English) on this system. */
  const tag = (language, system) => {
    for (const k of Object.keys(kept)) delete process.env[k];
    Object.assign(process.env, system);
    setLanguage(language, dir);
    return textEngineTag();
  };
  try {
    assert.equal(tag("en", { LANG: "en_US.UTF-8" }), "en");
    assert.equal(tag("en", { LANG: "en_US.UTF-8", LANGUAGE: "ja" }), "ja");
    assert.equal(tag("en", { LANG: "en_US.UTF-8", LANGUAGE: "zh_TW:en" }), "zh-TW");
    assert.equal(tag("en", { LANG: "en_US.UTF-8", LANGUAGE: "de:ko" }), "ko");
    assert.equal(tag("en", { LANG: "ja_JP.UTF-8" }), "ja-JP");
    assert.equal(tag("en", { LANG: "C", LANGUAGE: "ja" }), "en");
    assert.equal(tag("de", { LANG: "zh_CN.UTF-8" }), "zh-CN", "German words, a Chinese person");
    assert.equal(tag("ko", { LANG: "zh_CN.UTF-8" }), "ko", "the app's own comes first");
    // The list of all that the person reads is asked first, for the shapes alone.
    assert.equal(tag("en", { LANG: "en_US.UTF-8", PANGO_LANGUAGE: "en:ja" }), "ja");
    assert.equal(tag("en", { LANG: "en_US.UTF-8", PANGO_LANGUAGE: "en-US:zh-Hans:ja" }), "zh-Hans", "the first of the three");
    assert.equal(tag("en", { LANG: "en_US.UTF-8", LANGUAGE: "ko", PANGO_LANGUAGE: "en:ja" }), "ja", "before the words' setting");
    assert.equal(tag("en", { LANG: "ja_JP.UTF-8", PANGO_LANGUAGE: "en:de" }), "en", "a list with none of them");
    assert.equal(tag("en", { LANG: "ja_JP.UTF-8", PANGO_LANGUAGE: "" }), "ja-JP", "an empty one is none");
    assert.equal(tag("ko", { LANG: "en_US.UTF-8", PANGO_LANGUAGE: "en:ja" }), "ko", "the app's own comes first");
    // An app's own choice that has no file yet still shapes its Han characters.
    assert.equal(tag("zh-Hant", { LANG: "en_US.UTF-8" }), "zh-Hant");
    assert.equal(useLocale().language, "en");
    assert.equal(sent.at(-1), "zh-Hant", "a change of the tag alone is told");
  } finally {
    stop();
    for (const [k, v] of Object.entries(kept)) if (v === undefined) delete process.env[k];
    else process.env[k] = v;
    setLanguage("en", dir);
  }
});

test("setLanguage says which language is in use: English where the file is wrong or missing", () => {
  const dir = folder({ de: { messages: { hello: "Hallo {$name}" } }, fr: "{", ko: { messages: {} } });
  assert.equal(setLanguage("de", dir), "de");
  const error = console.error;
  console.error = () => {};
  try {
    assert.equal(setLanguage("fr", dir), "en", "a file that cannot be read");
  } finally {
    console.error = error;
  }
  assert.equal(String(hello()), "Hello Ada", "nothing of the German is left");
  assert.equal(setLanguage("sv", dir), "en", "no file");
  assert.equal(setLanguage("ko", dir), "ko");
  setLanguage("en", dir);
});
