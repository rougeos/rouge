// Dates and times as the person reads them: the words and their order in the app's language, the
// region and the 12- or 24-hour clock from the person's formats (`LC_ALL`, `LC_TIME`, `LANG`; D421).
// So English words with German formats read "Thu 15 Jan" and "16:40".
import { tagOf } from "./catalog.ts";
import { currentLanguage, environment, languageTag } from "./language.ts";

//
// Types.
//

/** The parts of a date to write. */
export type DateParts = Pick<Intl.DateTimeFormatOptions, "weekday" | "month" | "day" | "year">;

//
// Formatters.
//

const made = new Map<string, Intl.DateTimeFormat>();

function formatterOf(language: string, options: Intl.DateTimeFormatOptions): Intl.DateTimeFormat {
  const key = `${language} ${JSON.stringify(options)}`;
  let formatter = made.get(key);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat(language, options);
    made.set(key, formatter);
  }
  return formatter;
}

/** The locale of the person's formats; none where it is C's or not said. */
function formats(): string | undefined {
  const env = environment();
  const locale = env.LC_ALL || env.LC_TIME || env.LANG || "";
  return /^(C|POSIX)?([.@]|$)/.test(locale) ? undefined : tagOf(locale);
}

/** The language of the words, in the region of the formats where it names none of its own. */
function words(own: string | undefined): string {
  const language = new Intl.Locale(languageTag(currentLanguage()));
  const region = own === undefined ? undefined : new Intl.Locale(own).region;
  // English alone is the United States': what the desktop wrote before it knew of formats.
  return language.region || !region ? language.toString() : new Intl.Locale(language, { region }).toString();
}

/** English as our own texts write it: no commas in a date but the one before a year ("Thu Jan 15",
 *  "Thu Jan 15, 2026"), and a plain space before AM and PM. */
function asOurs(language: string, parts: Intl.DateTimeFormatPart[]): string {
  const isEnglish = language.startsWith("en");
  const text = parts
    .map(({ type, value }, i) => (isEnglish && type === "literal" && parts[i + 1]?.type !== "year" ? value.replaceAll(",", "") : value))
    .join("");
  return isEnglish ? text.replaceAll("\u202f", " ") : text;
}

//
// Dates and times.
//

/** `parts` of a date, in `timeZone` or the session's. */
export function formatDate(date: Date, parts: DateParts, timeZone?: string): string {
  const language = words(formats());
  return asOurs(language, formatterOf(language, { ...parts, timeZone }).formatToParts(date));
}

/** The hour and the minute, in `timeZone` or the session's. */
export function formatTime(date: Date, timeZone?: string): string {
  const own = formats();
  const language = words(own);
  const { hourCycle } = formatterOf(own ?? language, { hour: "numeric" }).resolvedOptions();
  return asOurs(language, formatterOf(language, { hour: "numeric", minute: "2-digit", hourCycle, timeZone }).formatToParts(date));
}
