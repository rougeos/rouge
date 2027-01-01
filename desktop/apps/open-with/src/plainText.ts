// The one way a stranger's text (the app's name, id, source, publisher and reason) reaches the
// question: nothing of it breaks a line, turns the writing around or ends our quotes.
import { cleaned, foreignName, isolated, unquoted } from "@rouge-kit/system";

/** `text` on one run of words, set apart from what stands around it. */
export const plain = (text: string): string => isolated(cleaned(text));

/** The same for what stands between our quotes: its own double quotes become single ones. */
export const quoted = (text: string): string => plain(unquoted(text));

/** What an app is called: its name, short, as the question for a password draws one (`foreignName`). Its id, whole,
 *  where it has no name or nothing of it is seen: it is never asked about as nobody (`isId`). */
export function asker(name: string | undefined, id: string): { readonly name: string; readonly isId: boolean } {
  const said = foreignName(name);
  return said === undefined ? { name: plain(id), isId: true } : { name: said, isId: false };
}
