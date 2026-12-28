// The translation files (node/catalogs.mjs, node/intl.mjs) over small packages: what `extract`
// keeps and marks, each thing `check` refuses, and a built app reading its catalogs.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, unlinkSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { checkLanguage, codeMessages, compileCatalogs, extract, isBroken, packagesOf, readTranslation } from "../node/catalogs.mjs";
import { intlCommand } from "../node/intl.mjs";

const KIT = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
mkdirSync(join(KIT, "tests", "run"), { recursive: true });
const ROOT = mkdtempSync(join(KIT, "tests", "run", "catalogs-"));
after(() => rmSync(ROOT, { recursive: true, force: true }));

let count = 0;
const HEAD = 'import { t, plural } from "@rouge-kit/intl";\n';
const source = (...texts) => HEAD + texts.map((text, i) => `export const m${i} = t\`${text}\`;\n`).join("");
/** A package with these sources under src. */
const pkg = (sources, kit = {}) => {
  const dir = join(ROOT, `p${++count}`);
  mkdirSync(join(dir, "src"), { recursive: true });
  writeFileSync(join(dir, "package.json"), JSON.stringify({ name: `p${count}`, type: "module", kit }));
  for (const [file, text] of Object.entries(sources)) writeFileSync(join(dir, "src", file), text);
  return dir;
};
const file = (dir, language = "de") => JSON.parse(readFileSync(join(dir, "locales", `${language}.json`), "utf8"));
const entries = (dir, language) => Object.values(file(dir, language).messages);
/** Sets the translation of the entry whose English is `english`. */
const fill = (dir, english, translation, language = "de") => {
  const all = file(dir, language);
  const entry = Object.values(all.messages).find((e) => JSON.stringify(e.source) === JSON.stringify(english));
  Object.assign(entry, { translation, state: "draft" });
  writeFileSync(join(dir, "locales", `${language}.json`), JSON.stringify(all));
};
const FILES = { match: ["count"], one: "{$count} file", other: "{$count} files" };

test("the files' form: a line for a line, slots for a choice, as the language has them", () => {
  const dir = pkg({ "a.ts": `${source("Open")}export const n = (count) => t\`\${plural(count, { _0: "No files", one: "# file", other: "# files" })}\`;\n` });
  assert.deepEqual(extract(dir, ["de", "ko", "ar"]), [
    "ar.json: 2 new, 0 changed (kept, stale), 0 removed, 0 kept",
    "de.json: 2 new, 0 changed (kept, stale), 0 removed, 0 kept",
    "ko.json: 2 new, 0 changed (kept, stale), 0 removed, 0 kept",
  ]);
  const [open, files] = entries(dir);
  assert.deepEqual(open, { source: "Open", where: ["src/a.ts:2"], state: "new", translation: "" });
  assert.deepEqual(files.source, { match: ["count"], 0: "No files", one: "{$count} file", other: "{$count} files" });
  assert.deepEqual(Object.keys(files.translation), ["0", "match", "one", "other"]);
  assert.deepEqual(Object.keys(entries(dir, "ko")[1].translation), ["0", "match", "other"]);
  assert.deepEqual(Object.keys(entries(dir, "ar")[1].translation).sort(), ["0", "few", "many", "match", "one", "other", "two", "zero"]);
  const before = readFileSync(join(dir, "locales", "de.json"), "utf8");
  extract(dir);
  assert.equal(readFileSync(join(dir, "locales", "de.json"), "utf8"), before, "a second run changes nothing");
});

test("a changed English keeps the translation as stale, never as current", () => {
  const dir = pkg({ "a.ts": source("Sync now", "Delete the folder", "Open") });
  extract(dir, ["de"]);
  fill(dir, "Sync now", "Jetzt abgleichen");
  fill(dir, "Delete the folder", "Ordner löschen");
  fill(dir, "Open", "Öffnen");
  // Two texts change at once, and one goes for an unlike one.
  writeFileSync(join(dir, "src", "a.ts"), source("Sync Now", "Delete this folder", "Paste"));
  assert.deepEqual(extract(dir), ["de.json: 1 new, 2 changed (kept, stale), 1 removed, 0 kept"]);
  const [sync, remove, paste] = entries(dir);
  assert.deepEqual([sync.state, sync.previous, sync.translation], ["stale", "Sync now", "Jetzt abgleichen"]);
  assert.deepEqual([remove.state, remove.previous, remove.translation], ["stale", "Delete the folder", "Ordner löschen"]);
  assert.deepEqual([paste.state, paste.translation], ["new", ""], "an unlike text takes no translation");
  const { problems } = checkLanguage(codeMessages(dir), dir, "de");
  assert.deepEqual(problems.map((p) => p.kind), ["stale", "stale", "missing"]);
  extract(dir);
  assert.equal(entries(dir)[0].state, "stale", "stale until someone says otherwise");
});

test("why a draft is a guess stays with the entry until its English changes", () => {
  const dir = pkg({ "a.ts": source("Keep Awake") });
  extract(dir, ["de"]);
  const all = file(dir);
  Object.assign(Object.values(all.messages)[0], { translation: "Wach bleiben", state: "draft", unsure: "no settled name" });
  writeFileSync(join(dir, "locales", "de.json"), JSON.stringify(all));
  extract(dir);
  assert.equal(entries(dir)[0].unsure, "no settled name");
  writeFileSync(join(dir, "src", "a.ts"), source("Keep awake"));
  extract(dir);
  assert.deepEqual([entries(dir)[0].state, entries(dir)[0].unsure], ["stale", undefined]);
});

test("a text moved to another file keeps its translation; moved and changed, it starts anew", () => {
  const dir = pkg({ "a.ts": source("Empty Trash", "Show all windows"), "b.ts": source("Name") });
  extract(dir, ["de"]);
  fill(dir, "Empty Trash", "Papierkorb leeren");
  fill(dir, "Show all windows", "Alle Fenster zeigen");
  unlinkSync(join(dir, "src", "a.ts"));
  writeFileSync(join(dir, "src", "c.ts"), source("Empty Trash", "Show all the windows"));
  assert.deepEqual(extract(dir), ["de.json: 1 new, 0 changed (kept, stale), 1 removed, 2 kept"]);
  const moved = entries(dir).find((e) => e.source === "Empty Trash");
  assert.deepEqual([moved.state, moved.translation, moved.where[0]], ["draft", "Papierkorb leeren", "src/c.ts:2"]);
  assert.equal(entries(dir).find((e) => e.source === "Show all the windows").translation, "");
});

test("each kind of fault in a translation", () => {
  const files = '.input {$count :integer}\n.match $count\none {{{$count} file}}\n* {{{$count} files}}';
  const kind = (message, translation) => readTranslation(message, translation, "de").problem?.kind;
  const slots = (one, other) => ({ match: ["count"], one, other });
  assert.equal(kind("Hello {$name}", "Hallo {$name"), "syntax");
  assert.equal(kind("Hello {$name}", "Hallo"), "value", "a value lost");
  assert.equal(kind("Hello {$name}", "Hallo {$name} {$other}"), "value", "a value added");
  assert.equal(kind("{#link}Open{/link}", "Öffnen"), "tag");
  assert.equal(kind("{#link}Open{/link}", "{#link}Öffnen"), "syntax");
  assert.equal(kind(files, slots("{$count} Datei", "")), "plural", "a form left empty");
  assert.equal(kind(files, { ...slots("{$count} Datei", "{$count} Dateien"), few: "x" }), "plural", "a form German has not");
  assert.equal(kind(files, "{$count} Dateien"), "plural", "a line for a choice");
  assert.equal(kind(files, slots("Eine Datei", "{$count} Dateien")), "value", "the number lost in a form");
  assert.equal(kind(files, slots("{$count} Datei", "{$count} Dateien")), undefined);
  assert.equal(kind(files, ".input {$count :integer}\n.match $count\n* {{{$count} Dateien}}"), undefined, "a shape of its own");
  assert.equal(readTranslation(files, slots("", ""), "de").problem, undefined, "none yet is not a fault");
  assert.equal(readTranslation(files, slots("{$count} Datei", "{$count} Dateien"), "de").text, files.replaceAll("files", "Dateien").replace("file}", "Datei}"));
});

test("check fails on a broken file, and with --release on a text missing or old in a declared language", () => {
  const dir = pkg({ "a.ts": source("Open") }, { languages: ["en", "de"] });
  const run = (...args) => {
    const out = [];
    const write = process.stdout.write;
    process.stdout.write = (s) => out.push(s);
    try {
      return { code: intlCommand(args, dir), out: out.join("") };
    } finally {
      process.stdout.write = write;
    }
  };
  run("add", "de");
  assert.equal(run("check").code, 0);
  const missing = run("check", "--release");
  assert.equal(missing.code, 1);
  assert.match(missing.out, /^de {2}missing {2}\S{8} {2}src\/a\.ts:2 /);
  fill(dir, "Open", "{$x}");
  assert.equal(run("check").code, 1);
  fill(dir, "Open", "Öffnen");
  assert.equal(run("check", "--release").code, 0);
  writeFileSync(join(dir, "locales", "de.json"), "{");
  assert.match(run("check").out, /de {2}syntax .*it is not JSON/);
  rmSync(join(dir, "locales", "de.json"));
  assert.equal(run("check", "--release").code, 1, "a declared language with no file");
});

test("the build's catalogs: declared ones gate the build, the app wins, broken files stop it", () => {
  const library = pkg({ "a.ts": source("Open", "Close") });
  const app = pkg({ "a.ts": source("Open") }, { languages: ["de"] });
  extract(library, ["de", "ko"]);
  fill(library, "Open", "Öffnen");
  extract(app, ["de"]);
  const packages = [library, app];
  assert.throws(() => compileCatalogs({ app, packages }), /missing[^]*Close|Close[^]*missing|de {2}missing/);
  fill(library, "Close", "Schließen");
  fill(app, "Open", "Aufmachen");
  const { de, ko } = compileCatalogs({ app, packages });
  assert.deepEqual([de.isDeclared, ko.isDeclared], [true, false]);
  assert.deepEqual(Object.values(de.messages).sort(), ["Aufmachen", "Schließen"]);
  assert.deepEqual(ko.messages, {}, "a half-done language that is not declared stops nothing");
  fill(library, "Close", "Schließen {$x}");
  assert.throws(() => compileCatalogs({ app, packages }), /value/);
});

test("a built app reads its language's file, and only a declared one from the session", async () => {
  const { bundle } = await import("../node/build.mjs");
  const dir = pkg({ "main.ts": `${HEAD}process.stdout.write(String(t\`Open\`));\n` }, { languages: ["de"] });
  extract(dir, ["de", "ko"]);
  fill(dir, "Open", "Öffnen");
  fill(dir, "Open", "열기", "ko");
  const out = join(dir, "dist", "app.mjs");
  await bundle({ entry: join(dir, "src", "main.ts"), outfile: out });
  assert.ok(existsSync(join(dir, "dist", "app.locales", "de.json")));
  const start = (env) => spawnSync(process.execPath, [out], { env: { PATH: process.env.PATH, ...env }, encoding: "utf8" }).stdout;
  assert.equal(start({ LANG: "de_CH.UTF-8" }), "Öffnen");
  assert.equal(start({ LANG: "ko_KR.UTF-8" }), "Open");
  assert.equal(start({ LANG: "ko_KR.UTF-8", KIT_LANG: "ko" }), "열기");
  assert.equal(start({}), "Open");
  assert.equal(packagesOf([join(dir, "src", "main.ts")]).length, 1);
});

test("a permission's reason is a text of the app: extracted with its place, and counted by check (T2304)", () => {
  const dir = pkg({ "a.ts": source("Open") }, { languages: ["de"], permissions: { microphone: { reason: "To record {notes}" } } });
  extract(dir, ["de"]);
  const entry = file(dir).messages["kit.permissions.microphone.reason"];
  assert.equal(entry.source, "To record \\{notes\\}");
  assert.deepEqual(entry.where, ["package.json: kit.permissions.microphone.reason"]);
  assert.match(entry.note, /at most 120 characters/);
  const { problems, count } = checkLanguage(codeMessages(dir), dir, "de");
  assert.equal(count, 2);
  assert.deepEqual(problems.map((p) => [p.kind, p.id === "kit.permissions.microphone.reason"]).sort(), [["missing", false], ["missing", true]]);
});
