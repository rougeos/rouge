// The language messages are formatted in: English, which the code is; the language of a compiled
// catalog, chosen when the app starts (catalog.ts); or a pseudo-language made from the English to
// show what was never wrapped (`KIT_LANG=pseudo-long`). A change while the app runs comes later,
// without a change at any call site.
import type { LanguageRules, Message, Pattern } from "./messageFormat.ts";
import { loadCatalog, type Catalog } from "./catalog.ts";

//
// Types.
//

/** "en", "pseudo-long", or a BCP 47 tag that a catalog was found for. */
export type Language = string;

export interface Choice {
  readonly language: Language;
  /** The language's plurals and numbers: a translation is formatted by these, English by `ENGLISH`. */
  readonly rules: LanguageRules;
  readonly catalog: Catalog | undefined;
}

//
// Constants.
//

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

/** A language's own rules, each of Intl's made at its first use. */
export function rulesOf(language: string): LanguageRules {
  const made = new Map<string, Intl.PluralRules | Intl.NumberFormat>();
  const of = <T extends Intl.PluralRules | Intl.NumberFormat>(key: string, make: () => T): T => {
    if (!made.has(key)) made.set(key, make());
    return made.get(key) as T;
  };
  const locale = new Intl.Locale(language) as Intl.Locale & { getTextInfo?: () => { direction?: string } };
  return {
    plural: (n, type) => of(type, () => new Intl.PluralRules(language, { type })).select(n),
    number: (n, fn) => of(fn, () => new Intl.NumberFormat(language, fn === "integer" ? { maximumFractionDigits: 0 } : {})).format(n),
    isRightToLeft: locale.getTextInfo?.().direction === "rtl",
  };
}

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

/** The compiled catalogs beside the module that runs: in a bundle, `app.locales` beside
 *  `app.mjs`; from the sources there is none, and the text is English. */
const catalogFolder = (): string | undefined =>
  import.meta.url?.startsWith("file:") ? process.getBuiltinModule("node:url").fileURLToPath(import.meta.url).replace(/\.[cm]?[jt]s$/, ".locales") : undefined;

function choose(env: Readonly<Record<string, string | undefined>>, folder: string | undefined): Choice {
  if (env.KIT_LANG === "pseudo-long") return { language: "pseudo-long", rules: ENGLISH, catalog: undefined };
  const catalog = folder ? loadCatalog(folder, env) : undefined;
  return catalog ? { language: catalog.language, rules: rulesOf(catalog.language), catalog } : { language: "en", rules: ENGLISH, catalog: undefined };
}

const environment = () => (typeof process === "undefined" ? {} : process.env);

let chosen: Choice | undefined;
const listeners = new Set<(language: Language) => void>();

/** Chosen at the first use, which is when the catalog is read: one file, once. */
export const currentChoice = (): Choice => (chosen ??= choose(environment(), catalogFolder()));

export const currentLanguage = (): Language => currentChoice().language;

/** For checks and tools, as `KIT_LANG` would have chosen it, from `folder`; an app's language is
 *  chosen at its start. */
export function setLanguage(language: Language, folder = catalogFolder()) {
  const before = currentLanguage();
  chosen = choose({ KIT_LANG: language }, folder);
  if (chosen.language === before) return;
  for (const listener of listeners) listener(chosen.language);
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
