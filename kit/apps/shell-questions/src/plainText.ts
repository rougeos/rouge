// The one way a stranger's text (the app's name, id, source, publisher and reason) reaches the
// question: nothing of it breaks a line, turns the writing around or ends our quotes.
import { isolated } from "@rouge-kit/system";

/** `text` on one run of words, set apart from what stands around it. */
export const plain = (text: string): string => isolated(text.replace(/[\p{Cc}\u2028\u2029]+/gu, " ").replace(/[\u200E\u200F\u061C]/g, ""));

/** The same for what stands between our quotes: its own double quotes become single ones. */
export const quoted = (text: string): string => plain(text.replace(/["“”„‟«»「」『』＂]/g, "'"));
