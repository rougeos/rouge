// What one key does to the pretend text of the accent menu's canvas entry (T2699), as the real menu would
// do it: a held letter opens the menu, or repeats where that is chosen; going on typing keeps the plain
// letter; and an accent key then a letter gives the letter with its accent, whichever is chosen. The true
// typing is the compositor's (T2693).
import { ACCENTS } from "./accentSamples.ts";

//
// Types.
//

export interface Typing {
  readonly text: string;
  /** The letter whose accents are offered: the last of the text. */
  readonly held: string | undefined;
  readonly marked: number | undefined;
  /** The accent key that was typed and waits for its letter. */
  readonly accentKey?: string;
  /** The keys whose repeats open no menu now: those of a bar that has closed, or of an accented letter. */
  readonly spent?: readonly string[];
}

//
// Constants.
//

/** The keys that stand for accent keys, which a US keyboard has none of: what each shows while it waits,
 *  and the mark it puts on a letter. */
export const ACCENT_KEYS: Readonly<Record<string, { readonly shown: string; readonly mark: string }>> = {
  "'": { shown: "´", mark: "\u0301" },
  "`": { shown: "`", mark: "\u0300" },
  "^": { shown: "^", mark: "\u0302" },
  "\"": { shown: "¨", mark: "\u0308" },
  "~": { shown: "~", mark: "\u0303" },
};

//
// Functions.
//

export function chosen(typing: Typing, index: number | undefined, by?: string): Typing {
  const accent = typing.held === undefined || index === undefined ? undefined : ACCENTS[typing.held]?.[index];
  const text = accent === undefined ? typing.text : typing.text.slice(0, -1) + accent;
  const spent = typing.held === undefined ? undefined : [typing.held, by ?? typing.held];
  return { text, held: undefined, marked: undefined, spent };
}

/** The key after an accent key. The space, or the accent key again, gives the mark itself; a letter that
 *  takes no such accent follows it. */
function accented(typing: Typing, accentKey: string, key: string): Typing {
  const { shown, mark } = ACCENT_KEYS[accentKey]!;
  const rest = { ...typing, accentKey: undefined };
  if (key === "Backspace" || key === "Escape") {
    return rest;
  }
  if (key.length !== 1) {
    return typing;
  }
  if (key === " " || key === accentKey) {
    return { ...rest, text: typing.text + shown, spent: undefined };
  }
  const joined = (key + mark).normalize("NFC");
  return { ...rest, text: typing.text + (joined.length === 1 ? joined : shown + key), spent: [key] };
}

export function typed(typing: Typing, key: string, isRepeat: boolean, opensMenu: boolean): Typing {
  // A letter still down after its bar closed (a number was typed, or Escape) does not open it again.
  if (isRepeat && opensMenu && typing.spent?.includes(key)) {
    return typing;
  }
  if (typing.accentKey !== undefined) {
    return isRepeat ? typing : accented(typing, typing.accentKey, key);
  }
  const accents = typing.held === undefined ? undefined : ACCENTS[typing.held];
  if (accents) {
    const count = accents.length;
    if (isRepeat && key.toLowerCase() === typing.held?.toLowerCase()) {
      return typing;
    }
    if (key === "ArrowRight" || key === "ArrowLeft") {
      const step = key === "ArrowRight" ? 1 : -1;
      const from = typing.marked ?? (step > 0 ? -1 : count);
      return { ...typing, marked: (from + step + count) % count };
    }
    if (key === "Enter") {
      return chosen(typing, typing.marked, key);
    }
    if (key === "Escape") {
      return chosen(typing, undefined, key);
    }
    const index = key === "0" ? 9 : Number(key) - 1;
    if (/^[0-9]$/.test(key) && index < count) {
      return chosen(typing, index, key);
    }
  }
  if (isRepeat && opensMenu && ACCENTS[key]) {
    return { ...typing, held: key, marked: undefined };
  }
  if (ACCENT_KEYS[key]) {
    return { text: typing.text, held: undefined, marked: undefined, accentKey: key };
  }
  if (key === "Backspace") {
    return { text: typing.text.slice(0, -1), held: undefined, marked: undefined };
  }
  if (key.length !== 1) {
    return typing;
  }
  return { text: typing.text + key, held: undefined, marked: undefined };
}
