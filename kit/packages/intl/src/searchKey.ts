// The form in which two texts are compared by a search (T3123). A letter with an accent can be
// stored as one character or as the letter and the accent apart, and both must be found: the text is
// composed (NFC), lower-cased as the language does it (Turkish has its own i), and composed again,
// since lower-casing can leave letters apart. Accents stay significant, and the text shown is never
// this one.
import { currentLanguage, languageTag, type Language } from "./language.ts";

/** `text` as a search compares it, by the app's language or by `language`. Bring both the text
 *  searched and the query to it. */
export function searchKey(text: string, language: Language = currentLanguage()): string {
  return text.normalize("NFC").toLocaleLowerCase(languageTag(language)).normalize("NFC");
}
