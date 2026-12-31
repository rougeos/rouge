// Where the lock screen's parts stand (T310, T1618; design/lock-screen.md, section 4), in points of
// a screen `h` high.

//
// Constants.
//

/** How far below the upper edge the time starts, as a share of the height. */
const CLOCK_TOP = 0.1;
/** The time's line, a gap and the date's (lockClock.tsx, lockDay.tsx). */
const CLOCK_H = 116 + 4 + 24;
/** How far above the lower edge the line under the field ends, as a share of the height: as far as
 *  the time starts below the upper one, so the two mirror each other and the middle stays free for
 *  the picture (T1618; a fixed distance was too little on a large display). */
const PROMPT_BOTTOM = 0.1;

/** The heights of what stands at the bottom, from the top down. */
export const PROMPT = {
  /** The picture, a gap and the name (lockPerson.tsx). */
  person: 96 + 12 + 28,
  gap: 20,
  field: 28,
  /** The line under the field, with the gap over it (lockPrompt.tsx). */
  message: 8 + 20,
} as const;

//
// Places.
//

export const clockTop = (h: number): number => Math.round(h * CLOCK_TOP);

/** The top of the person and the field, `blockH` high with the line under the field. On a low screen
 *  the space under it gives way first, so that it starts below the time; lower still, it stays on the
 *  screen and lies over the time. The controls are drawn over both, never covered. */
export const promptTop = (h: number, blockH: number): number =>
  Math.min(Math.max(h - Math.round(h * PROMPT_BOTTOM) - blockH, clockTop(h) + CLOCK_H), h - blockH);

/** The bar's distance from the screen's edges, clear of its rounded corners. */
export const barInset = (cornerRadius: number): number => 24 + Math.round(cornerRadius * 0.6);
