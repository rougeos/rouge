// What `kit-canvas snapshot` takes for a whole run: `--locale`, the language of our own texts and
// the person's formats for every entry drawn, as a session would set them; and `--now`, its time.
import { matchLanguage } from "../../intl/src/catalog.ts";

const PSEUDO = "pseudo-long";

/** `"de,en_GB"` as the tags asked for, each once; throws on what is no language. */
export function parseLocales(list) {
  const tags = list.split(",").map((name) => name.trim()).filter(Boolean).map((name) => {
    if (name === PSEUDO) return name;
    try {
      return Intl.getCanonicalLocales(name.replaceAll("_", "-"))[0];
    } catch {
      throw new Error(`--locale: "${name}" is not a language tag (de, en-GB, zh-CN, ${PSEUDO})`);
    }
  });
  if (!tags.length) throw new Error("--locale: no language named");
  return [...new Set(tags)];
}

/** Whether texts in `tag` come from these catalogs. English is the code's own, so it needs none. */
export function hasCatalog(tag, available) {
  return tag === PSEUDO || new Intl.Locale(tag).language === "en" || matchLanguage(tag, available) !== undefined;
}

/** `env` as a session in `tag` has it: `KIT_LANG` chooses the words, `LC_ALL` the formats, and
 *  nothing of the caller's own language is left to show through. The pseudo-language's formats are
 *  American English. */
export function localeEnv(tag, env) {
  const own = { ...env, KIT_LANG: tag, LC_ALL: `${(tag === PSEUDO ? "en-US" : tag).replaceAll("-", "_")}.UTF-8` };
  delete own.LANGUAGE;
  delete own.PANGO_LANGUAGE;
  return own;
}

/** `--now`: a day or an instant as ISO 8601 writes it, without a zone the machine's. */
export function parseNow(text) {
  if (!/^\d{4}-\d\d-\d\d(T\d\d:\d\d(:\d\d(\.\d+)?)?(Z|[+-]\d\d:?\d\d)?)?$/.test(text) || Number.isNaN(Date.parse(text))) {
    throw new Error(`--now: "${text}" is not a time (2027-01-02T10:12Z)`);
  }
  return text;
}
