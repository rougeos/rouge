// The one way a stranger's text (the app's name, id, source, publisher and reason) reaches the
// question: nothing of it breaks a line, turns the writing around or ends our quotes.
import { cleaned, isolated } from "@rouge-kit/system";

/** `text` on one run of words, set apart from what stands around it. */
export const plain = (text: string): string => isolated(cleaned(text));

/** The same for what stands between our quotes: its own double quotes become single ones. */
export const quoted = (text: string): string => plain(text.replace(/["“”„‟«»「」『』＂]/g, "'"));
