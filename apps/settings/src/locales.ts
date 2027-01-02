// The system's locales as Settings shows them: which the image has (os/docs/computer-answers.md,
// "What the image can offer"), and the names a person reads. A locale is `de_CH.UTF-8`,
// `sr_RS.UTF-8@latin`; the accounts service compares it as libc does (os/accounts/src/userdb.rs).

//
// Constants.
//

/** The scripts that a locale's modifier names, as a language tag writes them. */
const SCRIPTS: Readonly<Record<string, string>> = { latin: "Latn", cyrillic: "Cyrl", devanagari: "Deva" };

//
// Functions.
//

const partsOf = (locale: string) => {
  const [rest = "", modifier] = locale.split("@");
  const [place = "", set] = rest.split(".");
  return { place, set: set?.replace(/[^A-Za-z0-9]/g, "").toLowerCase(), modifier };
};

/** Two spellings of one locale have one key. */
export function localeKey(locale: string): string {
  const { place, set, modifier } = partsOf(locale);
  return `${place}${set ? `.${set}` : ""}${modifier ? `@${modifier}` : ""}`;
}

/** The UTF-8 locales among the names of the image's folders, as the service takes them. A folder
 *  with no character set in its name is UTF-8 (`hi_IN`), unless one beside it says it is the UTF-8
 *  one: the bare one is then in an older set. */
export function utf8Locales(folders: readonly string[]): readonly string[] {
  const keys = new Set(folders.map(localeKey));
  const found = folders.flatMap(folder => {
    const { place, set, modifier } = partsOf(folder);
    const isPlace = /^[a-z]{2,3}(_[A-Z]{2})?$/.test(place);
    const isUtf8 = set === "utf8" || (set === undefined && modifier !== "euro" && !keys.has(localeKey(`${place}.utf8${modifier ? `@${modifier}` : ""}`)));
    return isPlace && isUtf8 ? [`${place}.UTF-8${modifier ? `@${modifier}` : ""}`] : [];
  });
  return [...new Map(found.map(locale => [localeKey(locale), locale])).values()];
}

/** The language tag of a locale; none for a name that is not one. */
export function tagOfLocale(locale: string): string | undefined {
  const { place, modifier } = partsOf(locale);
  const [language, region] = place.split("_");
  const script = modifier ? SCRIPTS[modifier] : undefined;
  const tag = [language, script, region, modifier === "valencia" ? "valencia" : undefined].filter(Boolean).join("-");
  try {
    return Intl.getCanonicalLocales(tag)[0];
  } catch {
    return undefined;
  }
}

const nameIn = (tag: string, language: string) =>
  Intl.DisplayNames.supportedLocalesOf([language]).length > 0
    ? new Intl.DisplayNames([language], { type: "language", languageDisplay: "standard", fallback: "none" }).of(tag)
    : undefined;

/** A locale's name in the app's language and in its own. Where neither is known it is the locale
 *  itself; `own` is undefined where it says nothing more. */
export function localeNames(locale: string, language: string): { readonly name: string; readonly own: string | undefined } {
  const tag = tagOfLocale(locale);
  const name = tag ? nameIn(tag, language) : undefined;
  const own = tag ? nameIn(tag, tag) : undefined;
  return { name: name ?? own ?? locale, own: own !== name && name !== undefined ? own : undefined };
}

/** As it is searched: "Français" is found by "francais". */
export const plainText = (text: string) => text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase();
