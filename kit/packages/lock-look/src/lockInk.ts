// What the lock screen's letters on the picture (the time, the date, the person's name, the line under
// the field) are drawn in, so that they hold over a bright one (T2743; the owner, 2026-12-30: "detect
// what's under the text and switch between light or dark"). Worked out once from the picture, not
// followed while it moves, so that nothing flickers. Without one, as the screen is shipped: white.
import { createContext, use } from "react";

//
// Types.
//

export type InkText = "clock" | "date" | "name" | "line";

export interface Ink {
  readonly isDark: boolean;
  /** How strong the soft shade in the opposite tone is, 0 (none) to 1. */
  readonly shade: number;
}

/** What is under one text: the relative luminance that a tenth of it is darker than, and the one that a
 *  tenth is brighter than. */
export interface Under {
  readonly low: number;
  readonly high: number;
}

export interface LockInkValue {
  readonly inks: Readonly<Record<InkText, Ink>>;
  /** "contrast": a solid edge too, for Increase Contrast. "opaque": a solid plate, for Reduce
   *  Transparency. */
  readonly setting?: "contrast" | "opaque";
}

//
// Constants.
//

export const LockInk = createContext<LockInkValue | undefined>(undefined);

/** The contrast each text needs: the time is large, and the line's quiet note is drawn thinner than its
 *  color, so it is asked more of. */
const TARGETS: Record<InkText, number> = { clock: 3, date: 4.5, name: 4.5, line: 6 };
/** The luminance of the dark letters, `#1c1c1e`. */
const DARK = 0.0116;
/** A shade thinner than this does not show around the letters, and how much it grows with the need. */
const LEAST = 0.45;
const GROWTH = 1.4;
/** How much less shade dark letters must need before they are taken: white ones are the screen's own. */
const MARGIN = 0.15;

/** A relative luminance as the gray's value, 0 to 1, which is what a shade is mixed over. */
const gray = (luminance: number): number => (luminance <= 0.0031308 ? luminance * 12.92 : 1.055 * luminance ** (1 / 2.4) - 0.055);

/** How much of a black shade white letters need over this. */
const lightNeeds = (text: InkText, under: Under): number => {
  const brightest = 1.05 / TARGETS[text] - 0.05;
  return under.high <= brightest ? 0 : 1 - gray(brightest) / gray(under.high);
};

/** How much of a white shade dark letters need over this. */
const darkNeeds = (text: InkText, under: Under): number => {
  const darkest = TARGETS[text] * (DARK + 0.05) - 0.05;
  return under.low >= darkest ? 0 : (gray(darkest) - gray(under.low)) / (1 - gray(under.low));
};

const ink = (isDark: boolean, needs: number): Ink => ({ isDark, shade: needs < 0.05 ? 0 : Math.min(1, LEAST + GROWTH * needs) });

/** Each text by what is under it alone. */
export const inksByPlace = (unders: Readonly<Record<InkText, Under>>): Readonly<Record<InkText, Ink>> => {
  const one = (text: InkText) => {
    const [light, dark] = [lightNeeds(text, unders[text]), darkNeeds(text, unders[text])];
    return dark < light - MARGIN ? ink(true, dark) : ink(false, light);
  };
  return { clock: one("clock"), date: one("date"), name: one("name"), line: one("line") };
};

/** One tone for all of them, the one that needs the least shade in all; each still its own shade. */
export const inksTogether = (unders: Readonly<Record<InkText, Under>>): Readonly<Record<InkText, Ink>> => {
  const texts: readonly InkText[] = ["clock", "date", "name", "line"];
  const light = texts.reduce((all, t) => all + lightNeeds(t, unders[t]), 0);
  const dark = texts.reduce((all, t) => all + darkNeeds(t, unders[t]), 0);
  const isDark = dark < light - MARGIN;
  const one = (t: InkText) => ink(isDark, isDark ? darkNeeds(t, unders[t]) : lightNeeds(t, unders[t]));
  return { clock: one("clock"), date: one("date"), name: one("name"), line: one("line") };
};

/** How one text is drawn: undefined, as shipped. On a plate the letters are white. */
export const useInk = (text: InkText): Ink | undefined => {
  const value = use(LockInk);
  if (!value) { return undefined; }
  return value.setting === "opaque" ? { isDark: false, shade: 0 } : value.inks[text];
};
