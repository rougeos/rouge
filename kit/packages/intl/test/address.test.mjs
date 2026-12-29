// Each language speaks to the person in one way (the README, "Forms of address"; T2519): no
// translation of the library or of a program of the desktop has a word that gives away another.
import { readdirSync, readFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import assert from "node:assert/strict";

const KIT = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** A capitalized word inside a sentence: at a sentence's start it may be "its" or "they". */
const inside = (words) => new RegExp(`(?<![.!?:„“"…]\\s?)(?<!^)(?<!\\p{L})(?:${words})(?!\\p{L})`, "u");
const anywhere = (words, flags = "u") => new RegExp(`(?<!\\p{L})(?:${words})(?!\\p{L})`, flags);

// Only words that nothing else can be: "Controlli" is Italian for controls, "su" is Spanish for its.
const OTHER_FORM = {
  de: inside("Sie|Ihnen|Ihr|Ihre|Ihrem|Ihren|Ihrer"),
  es: anywhere("[Uu]sted(?:es)?|Pulse|Haga|Introduzca|Seleccione|Escriba|Elija|Vaya|Intente|Permita|Permítalo|Conecte|Compruebe|Espere|Pruebe"),
  fr: anywhere("tu|toi|ton", "iu"),
  it: anywhere("Lei|Inserisca|Prema|Chiuda|Scelga|Apra|Riprovi|Faccia|Attenda"),
  "pt-BR": anywhere("tu|teu|tua|teus|tuas", "iu"),
  ko: /(?:세요|까요|어요|아요|만요)(?![가-힣])/u,
  "zh-Hans": /您/u,
};

/** Every translation of every package and app under kit/, as `[where, text]`. */
function translations(language) {
  const out = [];
  for (const group of ["packages", "apps", "../desktop/apps", "../tools"]) {
    for (const name of readdirSync(join(KIT, group), { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name)) {
      const file = join(KIT, group, name, "locales", `${language}.json`);
      if (!existsSync(file)) continue;
      for (const [id, { translation }] of Object.entries(JSON.parse(readFileSync(file, "utf8")).messages)) {
        const texts = typeof translation === "string" ? [translation] : Object.entries(translation).filter(([key]) => key !== "match").map(([, text]) => text);
        out.push(...texts.map((text) => [`${group}/${name} ${id}`, text]));
      }
    }
  }
  return out;
}

for (const [language, other] of Object.entries(OTHER_FORM)) {
  test(`${language} speaks to the person in one way`, () => {
    const all = translations(language);
    assert.ok(all.length > 100, "the translations were not found");
    assert.deepEqual(all.filter(([, text]) => other.test(text)), []);
  });
}
