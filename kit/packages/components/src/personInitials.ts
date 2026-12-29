// The letters that stand for a person where there is no picture of them: the one rule, for every
// place that draws them.

const graphemes = new Intl.Segmenter(undefined, { granularity: "grapheme" });
const graphemesOf = (text: string): string[] => Array.from(graphemes.segment(text), s => s.segment);

/** A remark about the person, not a part of their name: in brackets, or a nickname in double quotes. */
const ASIDE = /\([^()]*\)|\[[^[\]]*\]|\{[^{}]*\}|<[^<>]*>|（[^（）]*）|【[^【】]*】|"[^"]*"|“[^“”]*”|«[^«»]*»/gu;

/** What parts two words. A hyphen and an apostrophe do not: "Jean-Luc" and "O'Brien" are one each. */
const BETWEEN = /[\s.,;:·•/\\|_+&–—()[\]{}<>（）【】"“”«»]+/u;

const LETTER = /[\p{L}\p{N}]/u;
const EMOJI = /\p{Extended_Pictographic}|\p{Regional_Indicator}/u;

/** A capital where that is one letter too. Georgian writes a name without them. */
const capitalOf = (letter: string): string => {
  const capital = letter.toUpperCase();
  return !/\p{Script=Georgian}/u.test(letter) && graphemesOf(capital).length === 1 ? capital : letter;
};

const wordsOf = (name: string): string[] => name.split(BETWEEN).filter(w => LETTER.test(w));

/**
 * The first letter of the first two words of `name`, each what a person sees as one letter. Asides
 * are passed over, unless the name is nothing else. A name with no letter or digit gives its first
 * emoji; with none of those either, the empty text.
 */
export const initialsOf = (name: string): string => {
  let bare = name;
  for (let before = ""; before !== bare; ) {
    before = bare;
    bare = bare.replace(ASIDE, " ");
  }
  const words = wordsOf(bare).length ? wordsOf(bare) : wordsOf(name);
  if (!words.length) return graphemesOf(name).find(g => EMOJI.test(g)) ?? "";
  const letters = words.slice(0, 2).map(w => capitalOf(graphemesOf(w).find(g => LETTER.test(g))!));
  // Two Arabic letters side by side would join into what reads as a word.
  return letters.join(letters.every(l => /\p{Script=Arabic}/u.test(l)) ? "\u2009" : "");
};
