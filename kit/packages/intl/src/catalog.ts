// The translations an app starts with: one compiled file for the language, written by the build
// beside the bundle (`app.mjs` has `app.locales/<language>.json`; `kit-react build`). The person's
// language picks only one the app declares (`kit.languages`); `KIT_LANG` picks any there is.
//
// A catalog is data that a stranger may send one day: whatever is wrong with it, the text is the
// English one and the app goes on.
import { parseMessage, type Message } from "./messageFormat.ts";
import { usesOf } from "./uses.ts";

//
// Types.
//

export interface Catalog {
  /** The language as it was asked for (`fr-CH`), for plurals, numbers and the text engine. */
  readonly language: string;
  readonly messages: ReadonlyMap<string, string>;
  /** Each translation read so far, by its id and English: none when it cannot be used. */
  readonly read: Map<string, Message | undefined>;
}

type Environment = Readonly<Record<string, string | undefined>>;

//
// Constants.
//

/** A catalog larger than this, or a message longer, is not one of ours. */
const MOST_BYTES = 4 * 1024 * 1024;
const MOST_CHARACTERS = 10_000;

//
// Which language.
//

/** A BCP 47 tag in its canonical form, or none: `fr_CH.UTF-8` is `fr-CH`. */
export function tagOf(name: string): string | undefined {
  try {
    return Intl.getCanonicalLocales(name.replace(/[.@].*$/, "").replaceAll("_", "-"))[0];
  } catch {
    return undefined;
  }
}

/** The languages of a list as gettext and Pango write it: `de:ko_KR`. */
export const tagsOf = (list: string): readonly string[] => list.split(":").flatMap((name) => tagOf(name) ?? []);

/** The languages wanted, first to last, and whether `KIT_LANG` asked for them. Without it they are
 *  the session's, as gettext reads them: `LANGUAGE`, a list, unless the locale is C's. */
export function wantedLanguages(env: Environment): { readonly languages: readonly string[]; readonly isAsked: boolean } {
  const isAsked = !!env.KIT_LANG;
  const locale = env.LC_ALL || env.LC_MESSAGES || env.LANG || "";
  const list = isAsked ? env.KIT_LANG as string : /^(C|POSIX)?([.@]|$)/.test(locale) ? "" : env.LANGUAGE || locale;
  return { languages: tagsOf(list), isAsked };
}

/** The catalog among `available` for a wanted language: the same language written in the same
 *  script (`zh-TW` is never given Simplified Chinese), of the same region when there is one. */
export function matchLanguage(wanted: string, available: readonly string[]): string | undefined {
  const of = (tag: string) => new Intl.Locale(tag).maximize();
  const want = of(wanted);
  const same = available.filter((tag) => tagOf(tag) === tag && of(tag).language === want.language && of(tag).script === want.script);
  return (
    same.find((tag) => tag === wanted) ??
    same.find((tag) => new Intl.Locale(tag).region === want.region) ??
    same.find((tag) => !new Intl.Locale(tag).region) ??
    same[0]
  );
}

//
// The file.
//

/** The compiled catalog for this environment from `folder`, or none: English. */
export function loadCatalog(folder: string, env: Environment): Catalog | undefined {
  const fs = process.getBuiltinModule("node:fs");
  const { languages, isAsked } = wantedLanguages(env);
  if (!languages.length) return undefined;
  let available: string[];
  try {
    available = fs.readdirSync(folder).flatMap((name) => (name.endsWith(".json") ? [name.slice(0, -5)] : [])).sort();
  } catch {
    return undefined;
  }
  for (const language of languages) {
    // The code is the English: nothing to read.
    if (new Intl.Locale(language).language === "en") return undefined;
    const found = matchLanguage(language, available);
    if (!found) continue;
    const path = `${folder}/${found}.json`;
    try {
      if (fs.statSync(path).size > MOST_BYTES) throw new Error("it is too large");
      const file = JSON.parse(fs.readFileSync(path, "utf8")) as { isDeclared?: unknown; messages?: unknown };
      if (typeof file.messages !== "object" || file.messages === null) throw new Error("it holds no messages");
      if (!isAsked && file.isDeclared !== true) continue;
      const messages = new Map(Object.entries(file.messages).filter((e): e is [string, string] => typeof e[1] === "string"));
      return { language, messages, read: new Map() };
    } catch (e) {
      console.error(`kit: the catalog ${path} cannot be read, so the text is English: ${(e as Error).message}`);
    }
  }
  return undefined;
}

//
// A message.
//

/** The translation of a message, or none: when there is none, or it names a value or a tag that
 *  the English does not have, or cannot be read. */
export function translationOf(catalog: Catalog, id: string, english: Message, source: string): Message | undefined {
  const key = `${id}\u001F${source}`;
  if (catalog.read.has(key)) return catalog.read.get(key);
  let found: Message | undefined;
  const text = catalog.messages.get(id);
  if (text && text.length <= MOST_CHARACTERS) {
    try {
      const message = parseMessage(text);
      const theirs = usesOf(message);
      const ours = usesOf(english);
      if ([...theirs.values].every((v) => ours.values.has(v)) && [...theirs.tags].every(([tag, n]) => n <= (ours.tags.get(tag) ?? 0))) found = message;
    } catch {
      // Not a message: the English is shown.
    }
  }
  catalog.read.set(key, found);
  return found;
}
