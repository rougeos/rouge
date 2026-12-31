// The language messages are formatted in: English, which the code is; the language of a compiled
// catalog, chosen when the app starts (catalog.ts); or a pseudo-language made from the English to
// show what was never wrapped (`KIT_LANG=pseudo-long`). `setLanguage` changes it while the program
// runs, and what is drawn follows at once (T2957).
import type { LanguageRules, Message, Pattern } from "./messageFormat.ts";
import { loadCatalog, tagsOf, wantedLanguages, type Catalog } from "./catalog.ts";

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
  /** The BCP 47 tag the text engine shapes by, which need not be the words' (`textTag`). */
  readonly textTag: string;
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

/** Japanese, Chinese and Korean write Han characters each in their own forms. */
const hasHanForms = (tag: string) => ["ja", "zh", "ko"].includes(new Intl.Locale(tag).language);

/**
 * The tag the text engine shapes by. A person's own files and names are in their languages whatever
 * the app's words are in, so an app that is in none of Japanese, Chinese and Korean takes the first
 * of those the person has, for its forms of Han characters. The person's are the list of all they
 * read, which the base gives each program for this alone (`PANGO_LANGUAGE`); without one, the
 * languages of the words (`LANGUAGE`, else the locale).
 */
function textTag(language: Language, env: Readonly<Record<string, string | undefined>>): string {
  const words = languageTag(language);
  const asked = env.KIT_LANG && env.KIT_LANG !== "pseudo-long" ? wantedLanguages(env).languages : [];
  const person = env.PANGO_LANGUAGE ? tagsOf(env.PANGO_LANGUAGE) : wantedLanguages({ ...env, KIT_LANG: undefined }).languages;
  return [words, ...asked, ...person].find(hasHanForms) ?? words;
}

function choose(env: Readonly<Record<string, string | undefined>>, folder: string | undefined): Choice {
  const of = (language: Language, rules: LanguageRules, catalog?: Catalog) => ({ language, rules, catalog, textTag: textTag(language, env) });
  if (env.KIT_LANG === "pseudo-long") return of("pseudo-long", ENGLISH);
  const catalog = folder ? loadCatalog(folder, env) : undefined;
  return catalog ? of(catalog.language, rulesOf(catalog.language), catalog) : of("en", ENGLISH);
}

export const environment = (): Readonly<Record<string, string | undefined>> => (typeof process === "undefined" ? {} : process.env);

let chosen: Choice | undefined;
const listeners = new Set<(language: Language) => void>();

/** Chosen at the first use, which is when the catalog is read: one file, once. */
export const currentChoice = (): Choice => (chosen ??= choose(environment(), catalogFolder()));

export const currentLanguage = (): Language => currentChoice().language;

/** For the renderer: the text engine's tag. */
export const textEngineTag = (): string => currentChoice().textTag;

/**
 * Changes the language of the running program, as when a person has just chosen it (T2957): `de`,
 * `pt-BR`. Without a call the language is the one chosen at the start. Returns the language now in
 * use: "en" where the bundle has no translation for the one asked, or its file is wrong.
 *
 * The renderer then draws everything again in one batch, after the turn that called it: text, dates,
 * numbers, the names assistive technology hears, list and table rows, the window's title and menus,
 * and the text engine's tag. Elements stay the ones they were, so the focus, typed text, the scroll
 * place and every component's state stay. What is not made again: text an app has kept as a string,
 * in a module's constant, in state, or in a `useMemo` that does not have the language among its
 * dependencies (`useLocale().language`). The process's own environment, which a program it starts
 * takes, and the system's settings are left as they are.
 *
 * `folder` is for tests: where the catalogs are.
 */
export function setLanguage(language: Language, folder = catalogFolder()): Language {
  const before = currentChoice();
  chosen = choose({ ...environment(), KIT_LANG: language }, folder);
  if (chosen.language !== before.language || chosen.textTag !== before.textTag) {
    for (const listener of listeners) listener(chosen.language);
  }
  return chosen.language;
}

/** Calls `listener` with the words' language when it or the text engine's tag changes; returns what
 *  stops it. The renderer uses it to draw everything again, and to tell the text engine. */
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
