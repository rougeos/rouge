// The two aids of the Accessibility tile, and what a press on it makes of them: off, or back what it
// turned off last. That is kept here for the program's life, as the column is made anew each time it
// opens. It has no import, so that its test runs in plain Node.

export interface Aids {
  readonly isContrastHigh: boolean;
  readonly isMotionReduced: boolean;
}

// With nothing seen on before, a press turns on contrast.
let before: Aids = { isContrastHigh: true, isMotionReduced: false };

export function pressedAids(now: Aids): Aids {
  if (now.isContrastHigh || now.isMotionReduced) {
    before = now;
    return { isContrastHigh: false, isMotionReduced: false };
  }
  return before;
}
