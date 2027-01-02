// A name that whoever made or named a thing wrote: a stranger's text, as of a disk or a Bluetooth
// device. What every client of such names shares: printing one does not show it, it stands in an isolate
// without the characters that turn the direction of writing, so that it cannot reorder what is around
// it, and a second thing of the same name is told apart by its number.
import { t, type Text } from "@rouge-kit/intl";

export class StrangerName {
  readonly text: string;

  constructor(text: string) {
    this.text = text;
  }

  [Symbol.for("nodejs.util.inspect.custom")](): string {
    return `${this.constructor.name}(…)`;
  }
}

/** `text` on one line, without the characters that turn the direction of writing. */
export const cleaned = (text: string): string =>
  text.replace(/[\p{Cc}\u2028\u2029]+/gu, " ").replace(/[\u061C\u200E\u200F\u202A-\u202E\u2066-\u2069]/g, "");

export const isolated = (text: string): string => `\u2068${text.replace(/[\u202A-\u202E\u2066-\u2069]/g, "")}\u2069`;

/** How much of a name `foreignName` keeps, in characters as they are seen. It is its own text, and may be as long
 *  as it likes. */
const NAME_MAX = 40;
/** What one drawn character holds at the most: marks and joiners over or beside its letter, taken together, and
 *  code points in all. (An emoji of several people is seven or so.) */
const MARKS_MAX = 3;
const CLUSTER_MAX = 12;
const MARK = /[\p{M}\u200C\u200D]/u;
/** What takes no room and is not seen, but for the two that join letters in some scripts. */
const UNSEEN = /(?![\u200C\u200D])\p{Default_Ignorable_Code_Point}|\u2800/gu;
/** Every mark that opens or closes a quotation in some language, and what looks like a double one. (Not the single
 *  ones, which are a name's apostrophes too.) */
const QUOTES = /["“”„‟«»「」『』＂〝〞〟ʺˮ˝″❝❞🙶🙷🙸]/gu;
const characters = new Intl.Segmenter(undefined, { granularity: "grapheme" });

/** `text` with no mark that could end the quotes around it. */
export const unquoted = (text: string): string => text.replace(QUOTES, "'");

/** One drawn character with no pile of marks, which would be drawn over the lines beside it. */
function tamed(cluster: string): string {
  let marks = 0;
  return [...cluster].filter(one => !MARK.test(one) || ++marks <= MARKS_MAX).slice(0, CLUSTER_MAX).join("");
}

/** A name that is not ours (an app's, a network's, a device's) as one short line, or one of `most` characters, set apart from what stands around
 *  it, that cannot close our quotes; undefined where nothing of it is seen. */
export function foreignName(said: string | undefined, most = NAME_MAX): string | undefined {
  const text = cleaned(said ?? "").replace(UNSEEN, "").replace(/\s+/g, " ").trim();
  if (text.replace(/[\u200C\u200D\s]/g, "") === "") {
    return undefined;
  }
  const seen = [...characters.segment(text)].map(one => tamed(one.segment));
  const kept = seen.length > most ? `${seen.slice(0, most).join("").trimEnd()}…` : seen.join("");
  return isolated(unquoted(kept));
}

export const numbered = (name: Text, number: number): Text =>
  number > 1 ? t({ note: "Two things, such as disks or devices, have the same name: this is the second, third and so on" })`${name} (${number})` : name;
