// What the emoji picker knows of an emoji (T616; kit/docs/proposals/emoji-picker.md): its text,
// its name and keywords in the person's language, its category, and whether it takes a skin tone.
// The real catalog comes from a data set the owner has not chosen yet (the proposal's "The
// data"); the prototype's is made up by hand (sample.ts).

//
// Types.
//

/** The categories, in the order the grid and the category bar show them. */
export type CategoryId = "smileys" | "people" | "nature" | "food" | "activities" | "travel" | "objects" | "symbols" | "flags";

/** No tone (the yellow default) or one of the five skin tones, lightest first. */
export type Tone = 0 | 1 | 2 | 3 | 4 | 5;

export interface Emoji {
  /** The emoji's text without a tone: one code point or a sequence. Also its key. */
  readonly text: string;
  /** Its name in the person's language, as shown at the panel's foot and read by assistive
   *  technology. */
  readonly name: string;
  /** Other words it is found by. */
  readonly keywords: readonly string[];
  readonly category: CategoryId;
  /** It takes a skin tone. */
  readonly hasTones: boolean;
}

/** What draws the emoji: the platform's own emoji font; the font tried beside it (the entry that
 *  compares them, emojiPicker.canvas.tsx); or none, a stand-in (below, `standIn`), for a picture
 *  that must hold no maker's emoji artwork. */
export type Drawing = "system" | "trial" | "standIn";

//
// Constants.
//

export const CATEGORIES: readonly CategoryId[] = ["smileys", "people", "nature", "food", "activities", "travel", "objects", "symbols", "flags"];

export const TONES: readonly Tone[] = [0, 1, 2, 3, 4, 5];

/** The skin tone modifiers, U+1F3FB to U+1F3FF, by tone. */
const MODIFIERS = ["", "\u{1F3FB}", "\u{1F3FC}", "\u{1F3FD}", "\u{1F3FE}", "\u{1F3FF}"];

const PRESENTATION = "\u{FE0F}";

//
// Helpers.
//

/** The emoji's text in a tone: the modifier goes after its first code point, which loses the
 *  presentation selector that may follow it (✌️ + tone is U+270C U+1F3FD). A sequence of people
 *  joined by U+200D takes the tone on its first person only, in this prototype. */
export function withTone(text: string, tone: Tone): string {
  if (tone === 0) {
    return text;
  }
  const points = [...text];
  const rest = points.slice(1);
  const tail = rest[0] === PRESENTATION ? rest.slice(1) : rest;
  return points[0] + MODIFIERS[tone] + tail.join("");
}

/** The tone a text is in, from its first modifier; 0 for none. */
export function toneIn(text: string): Tone {
  const at = MODIFIERS.findIndex((m, i) => i > 0 && text.includes(m));
  return (at > 0 ? at : 0) as Tone;
}

/** What a picture draws instead of an emoji: the first letter of its name, and its tone's
 *  number when it has one (emojiGrid.tsx). */
export function standIn(name: string, text: string): string {
  const tone = toneIn(text);
  return tone === 0 ? [...name][0] : `${[...name][0]}${tone}`;
}
