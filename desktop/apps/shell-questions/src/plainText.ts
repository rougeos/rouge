// The one way a stranger's text (the app's name, id, source, publisher and reason) reaches the
// question: nothing of it breaks a line, turns the writing around or ends our quotes.
import { cleaned, foreignName, isolated, unquoted } from "@rouge-kit/system";

/** `text` on one run of words, set apart from what stands around it. */
export const plain = (text: string): string => isolated(cleaned(text));

/** The same for what stands between our quotes: its own double quotes become single ones. */
export const quoted = (text: string): string => plain(unquoted(text));

/** An app's, a program's or a disk's name: short too, as the question for a password draws one (`foreignName`).
 *  Empty where nothing of it is seen. */
export const named = (name: string): string => foreignName(name) ?? isolated("");
