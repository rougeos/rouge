// The language messages are formatted in. Stage 1 of the build plan (the proposal's section 9.2)
// has two: English, and a pseudo-language made from the English to show what was never wrapped
// (`KIT_LANG=pseudo-long`). Other languages, their catalogs and a change while the app runs come
// with the later stages, without a change at any call site.
import type { LanguageRules, Message, Pattern } from "./messageFormat.ts";

//
// Types.
//

export type Language = "en" | "pseudo-long";

//
// Constants.
//

const LANGUAGES: readonly Language[] = ["en", "pseudo-long"];

const cardinal = new Intl.PluralRules("en");
const ordinal = new Intl.PluralRules("en", { type: "ordinal" });
const integer = new Intl.NumberFormat("en", { maximumFractionDigits: 0 });
const decimal = new Intl.NumberFormat("en");

/** English's rules, CLDR's through the platform's Intl; the pseudo-language uses them too. */
export const ENGLISH: LanguageRules = {
  plural: (n, type) => (type === "ordinal" ? ordinal : cardinal).select(n),
  number: (n, fn) => (fn === "integer" ? integer : decimal).format(n),
  isRightToLeft: false,
};

// Letters with marks that Latin fonts carry (Latin-1 and Latin Extended-A), so that pseudo text
// stays readable and is drawn in the app's own font.
const ACCENTS: Readonly<Record<string, string>> = {
  a: "å", c: "ç", d: "ď", e: "é", g: "ĝ", h: "ĥ", i: "î", j: "ĵ", k: "ķ", l: "ļ", n: "ñ", o: "ö", r: "ŕ", s: "š", t: "ţ", u: "û", w: "ŵ", y: "ý", z: "ž",
  A: "Å", C: "Ç", D: "Ď", E: "É", G: "Ĝ", H: "Ĥ", I: "Î", J: "Ĵ", K: "Ķ", L: "Ļ", N: "Ñ", O: "Ö", R: "Ŕ", S: "Š", T: "Ţ", U: "Û", W: "Ŵ", Y: "Ý", Z: "Ž",
};

export const PSEUDO_OPEN = "⟦";
export const PSEUDO_CLOSE = "⟧";
const PSEUDO_PAD = "·";

//
// The current language.
//

const fromEnvironment = (): Language => {
  const asked = typeof process === "undefined" ? undefined : process.env.KIT_LANG;
  return LANGUAGES.find((l) => l === asked) ?? "en";
};

let current: Language = fromEnvironment();
const listeners = new Set<(language: Language) => void>();

export const currentLanguage = (): Language => current;

/** For checks and tools; an app's language comes from `KIT_LANG` (and later from the system). */
export function setLanguage(language: Language) {
  if (language === current) return;
  current = language;
  for (const listener of listeners) listener(language);
}

/** Calls `listener` with each new language; returns what stops it. The renderer uses it to keep
 *  the text engine in the app's language. */
export function onLanguageChange(listener: (language: Language) => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** The language as a BCP 47 tag, for code that is not ours (the text engine): the pseudo-language
 *  is English. */
export const languageTag = (language: Language): string => (language === "pseudo-long" ? "en" : language);

//
// The pseudo-language.
//

const accent = (pattern: Pattern): Pattern =>
  pattern.map((p) => (p.kind === "text" ? { kind: "text", value: p.value.replace(/[A-Za-z]/g, (c) => ACCENTS[c] ?? c) } : p));

/** The message with its words accented and its values, markup and choices as they were. */
export function pseudoMessage(m: Message): Message {
  return m.kind === "pattern" ? { ...m, pattern: accent(m.pattern) } : { ...m, variants: m.variants.map((v) => ({ ...v, pattern: accent(v.pattern) })) };
}

/**
 * The padding a translation would add to a text of this length: the W3C's table of how much
 * longer translations run than English (short texts the most), as a row of middle dots.
 */
export function pseudoPadding(length: number): string {
  const factor = length <= 10 ? 2 : length <= 20 ? 1.8 : length <= 30 ? 1.6 : length <= 50 ? 1.4 : 1.3;
  return PSEUDO_PAD.repeat(Math.round(length * (factor - 1)));
}
