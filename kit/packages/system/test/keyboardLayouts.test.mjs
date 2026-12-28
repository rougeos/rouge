// The keyboard layouts and their names (src/keyboardLayouts.ts; T2481), over a folder of shared files made for
// the test: the names in English and in the app's language, one with no translation, where each language's
// translations are looked for, and the name of a saved layout. On a system that has the list, its own too.
// Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { setLanguage } from "@rouge-kit/intl";
import { current, keyboard, layoutName, watch } from "../src/index.ts";
import { keyboardLayoutsAt } from "../src/keyboardLayouts.ts";

const LIST = `// Rules for the test
! model
  pc105           Generic 105-key PC

! layout
  us              English (US)
  ch              German (Switzerland)
  mm              Burmese
  custom          A user-defined custom Layout

! variant
  fr              ch: French (Switzerland)
  mara            mm: Mara
  snd             pk: Sindhi (M.B. Sindhi)

! option
  grp             Switching to another layout
`;
const GERMAN = { "English (US)": "Englisch (USA)", "German (Switzerland)": "Deutsch (Schweiz)", "French (Switzerland)": "Französisch (Schweiz)", "Generic 105-key PC": "Generische PC-Tastatur" };

const top = realpathSync(mkdtempSync(join(tmpdir(), "kit-layouts-test-")));
process.on("exit", () => rmSync(top, { recursive: true, force: true }));
const catalogs = join(top, "catalogs");
mkdirSync(catalogs);
for (const language of ["de", "pt-BR", "zh-Hans"]) {
  writeFileSync(join(catalogs, `${language}.json`), JSON.stringify({ language, isDeclared: true, messages: {} }));
}
let made = 0;

/** A compiled file of gettext's, as msgfmt writes it: a head, the two tables, then the texts, each with a zero after it. */
function compiled(translations) {
  const pairs = [["", "Content-Type: text/plain; charset=UTF-8\n"], ...Object.entries(translations)].sort(([a], [b]) => (a < b ? -1 : 1));
  const tables = Buffer.alloc(28 + 16 * pairs.length);
  [0x950412de, 0, pairs.length, 28, 28 + 8 * pairs.length, 0, 0].forEach((n, i) => tables.writeUInt32LE(n, 4 * i));
  const texts = [];
  let at = tables.length;
  [0, 1].forEach(side => pairs.forEach((pair, i) => {
    const text = Buffer.from(`${pair[side]}\0`);
    tables.writeUInt32LE(text.length - 1, 28 + 8 * (side * pairs.length + i));
    tables.writeUInt32LE(at, 32 + 8 * (side * pairs.length + i));
    texts.push(text);
    at += text.length;
  }));
  return Buffer.concat([tables, ...texts]);
}

/** A system's shared files: the list (null: none), and translations by gettext's name of the language. */
function shared(translations = {}, list = LIST) {
  const share = join(top, `share-${++made}`);
  const files = Object.entries(translations).map(([folder, words]) => [`locale/${folder}/LC_MESSAGES/xkeyboard-config-2.mo`, compiled(words)]);
  mkdirSync(share);
  for (const [path, bytes] of [...(list === null ? [] : [["X11/xkb/rules/evdev.lst", list]]), ...files]) {
    mkdirSync(dirname(join(share, path)), { recursive: true });
    writeFileSync(join(share, path), bytes);
  }
  return keyboardLayoutsAt(share);
}

/** Watches `source` until it says something that `isIt`, and gives that; its last word after two seconds. */
async function said(source, isIt = value => value.kind !== "unknown") {
  const stop = watch(source, () => undefined);
  for (let i = 0; i < 200 && !isIt(current(source)); i++) await sleep(10);
  const value = current(source);
  stop();
  return value;
}
const namesOf = value => value.value?.map(one => `${one.layout}(${one.variant}) ${one.name}`);

test("in English, each layout and variant by its own name, and not the one that a person writes themselves", async () => {
  setLanguage("en", catalogs);
  assert.deepEqual(namesOf(await said(shared({ de: GERMAN }))), [
    "us() English (US)", "ch() German (Switzerland)", "mm() Burmese", "ch(fr) French (Switzerland)", "mm(mara) Mara", "pk(snd) Sindhi (M.B. Sindhi)",
  ]);
});

test("in the app's language, and in English what has no translation", async () => {
  setLanguage("de", catalogs);
  const { value } = await said(shared({ de: GERMAN }));
  assert.equal(layoutName(value, { layout: "ch", variant: "fr" }), "Französisch (Schweiz)");
  assert.equal(layoutName(value, { layout: "pk", variant: "snd" }), "Sindhi (M.B. Sindhi)");
  assert.equal(value.find(one => one.name === "Deutsch (Schweiz)").englishName, "German (Switzerland)");
});

test("in English where the system has no translations for the app's language", async () => {
  setLanguage("de", catalogs);
  assert.equal(namesOf(await said(shared()))[0], "us() English (US)");
});

test("a language's translations are its country's, else its own, else its usual country's", async () => {
  const of = async (language, folders) => {
    setLanguage(language, catalogs);
    return namesOf(await said(shared(Object.fromEntries(folders.map(folder => [folder, { "English (US)": folder }])))))[0];
  };
  assert.equal(await of("pt-BR", ["pt", "pt_BR"]), "us() pt_BR");
  assert.equal(await of("pt-PT", ["pt", "pt_BR"]), "us() pt");
  assert.equal(await of("zh-Hans", ["zh_CN", "zh_TW"]), "us() zh_CN");
  assert.equal(await of("zh-Hans-SG", ["zh_CN", "zh_TW"]), "us() zh_CN");
});

test("the names follow the app's language", async () => {
  setLanguage("en", catalogs);
  const source = shared({ de: GERMAN });
  const stop = watch(source, () => undefined);
  const first = await said(source);
  setLanguage("de", catalogs);
  const then = await said(source, value => value.value?.[0].name !== "English (US)");
  stop();
  assert.deepEqual([first.value[0].name, then.value[0].name], ["English (US)", "Englisch (USA)"]);
});

test("a system without the list has no layouts to name", async () => {
  assert.deepEqual(await said(shared({ de: GERMAN }, null)), { kind: "noService" });
});

test("a saved layout: the first of a list, and no name for one that the system does not have", async () => {
  setLanguage("en", catalogs);
  const { value } = await said(shared());
  const name = (layout, variant = "") => layoutName(value, { layout, variant });
  assert.equal(name("ch"), "German (Switzerland)");
  assert.equal(name("ch,us", "fr,"), "French (Switzerland)");
  assert.deepEqual([name("xx"), name("ch", "xx"), name(""), name("custom")], [undefined, undefined, undefined, undefined]);
});

const SYSTEMS = "/usr/share/X11/xkb/rules/evdev.lst";
test("the system's own list", { skip: !existsSync(SYSTEMS) && `there is no ${SYSTEMS} here` }, async () => {
  setLanguage("en", catalogs);
  const { value } = await said(keyboard.layouts);
  assert.ok(value.length > 500, `${value.length} layouts`);
  assert.equal(layoutName(value, { layout: "us", variant: "" }), "English (US)");
  assert.equal(layoutName(value, { layout: "ch", variant: "fr" }), "French (Switzerland)");
});
