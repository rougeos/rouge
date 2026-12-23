// The emoji picker's search (T616; kit/docs/proposals/emoji-picker.md, "Search"): every
// keystroke searches the whole catalog at once, in the person's language, with no wait and no
// index on disk. What it matches, and in what order:
//
// - Each word typed must start a word of the emoji's name or of its keywords ("thu up" finds
//   Thumbs up); a word of three letters or more may also be found inside a name ("ball" finds
//   Basketball). Case and accents are ignored ("cafe" finds "café").
// - A name that is the query, or starts with it, comes first; then words of the name, then
//   keywords, then words found inside a name.
// - What the person uses often is lifted, by a little more than a name's start is worth:
//   "heart" gives the red heart they use before the heart hands they never did; but a keyword
//   never passes a whole word of the name. Among equals, the catalog's order.
//
// Text in a script written without spaces between words (Chinese, Japanese, Thai) is matched
// anywhere in the name and keywords, since a word cannot be told from its neighbor.
import type { Emoji } from "./emoji.ts";

//
// Types.
//

interface Entry {
  readonly emoji: Emoji;
  readonly order: number;
  /** The whole name, folded. */
  readonly name: string;
  readonly nameWords: readonly string[];
  readonly keywords: readonly string[];
  /** The name and keywords together, folded, for scripts without spaces. */
  readonly all: string;
}

export interface SearchIndex {
  readonly entries: readonly Entry[];
}

//
// Constants.
//

// What each kind of match is worth, for one word typed.
const NAME_WORD = 6;
const NAME_PREFIX = 4;
const KEYWORD_WORD = 3;
const KEYWORD_PREFIX = 2;
const INSIDE = 1;
// The whole query against the whole name.
const WHOLE_NAME = 12;
const NAME_START = 2;

// What use is worth: USE_WEIGHT for each doubling of an emoji's uses, at most USE_MAX, which is
// more than NAME_START and less than NAME_WORD - KEYWORD_WORD.
const USE_WEIGHT = 1;
const USE_MAX = 2.5;

/** A word this long or longer may be found inside a name, not only at a word's start. */
const INSIDE_MIN = 3;

const MARKS = /\p{M}+/gu;
const SEPARATORS = /[^\p{L}\p{N}]+/gu;
const UNSPACED = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Thai}\p{Script=Lao}\p{Script=Khmer}\p{Script=Myanmar}]/u;

//
// Helpers.
//

/** Lower case, accents removed, every run of punctuation and spaces one space. */
export function fold(text: string): string {
  return text.normalize("NFD").replace(MARKS, "").toLowerCase().replace(SEPARATORS, " ").trim();
}

export function buildIndex(emoji: readonly Emoji[]): SearchIndex {
  return {
    entries: emoji.map((e, order) => {
      const name = fold(e.name);
      const keywords = e.keywords.map(fold).filter((k) => k !== "");
      return { emoji: e, order, name, nameWords: name.split(" "), keywords, all: [name, ...keywords].join(" ") };
    }),
  };
}

/** What one word typed is worth against an entry: 0 when it matches nothing. */
function wordScore(entry: Entry, word: string, isUnspaced: boolean): number {
  if (isUnspaced) {
    return entry.all.includes(word) ? NAME_PREFIX : 0;
  }
  let best = 0;
  for (const w of entry.nameWords) {
    if (w === word) {
      return NAME_WORD;
    }
    if (w.startsWith(word)) {
      best = NAME_PREFIX;
    }
  }
  if (best > 0) {
    return best;
  }
  for (const k of entry.keywords) {
    if (k === word) {
      return KEYWORD_WORD;
    }
    if (k.startsWith(word)) {
      best = KEYWORD_PREFIX;
    }
  }
  if (best > 0) {
    return best;
  }
  return word.length >= INSIDE_MIN && entry.name.includes(word) ? INSIDE : 0;
}

/** The emoji that match `query`, best first. `uses` is how much each emoji (by its text) has
 *  been used, recent uses counting more (about one a use); an emoji not in it never was. */
export function search(index: SearchIndex, query: string, uses: ReadonlyMap<string, number>): Emoji[] {
  // A pasted emoji finds itself (with or without its presentation selector).
  const typed = query.trim().replace(/\uFE0F/g, "");
  const same = typed === "" ? undefined : index.entries.find((e) => e.emoji.text.replace(/\uFE0F/g, "") === typed);
  if (same) {
    return [same.emoji];
  }
  const folded = fold(query);
  if (folded === "") {
    return [];
  }
  const words = folded.split(" ");
  const isUnspaced = UNSPACED.test(folded);
  const found: { entry: Entry; score: number; used: number }[] = [];
  for (const entry of index.entries) {
    let score = 0;
    for (const word of words) {
      const s = wordScore(entry, word, isUnspaced);
      if (s === 0) {
        score = 0;
        break;
      }
      score += s;
    }
    if (score === 0) {
      continue;
    }
    if (entry.name === folded) {
      score += WHOLE_NAME;
    } else if (entry.name.startsWith(folded)) {
      score += NAME_START;
    }
    const used = uses.get(entry.emoji.text) ?? 0;
    found.push({ entry, score: score + Math.min(USE_MAX, USE_WEIGHT * Math.log2(1 + used)), used });
  }
  found.sort((a, b) => b.score - a.score || b.used - a.used || a.entry.order - b.entry.order);
  return found.map((f) => f.entry.emoji);
}
