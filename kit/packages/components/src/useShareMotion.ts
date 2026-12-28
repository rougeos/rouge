// The share a progress bar or a spinner draws, and how long it takes to it (T804, T1925). A new
// share is travelled to over about the time between the last two shares (0.2 to 2 s): updates once
// a second make one movement that does not stop. It is so one update behind and never shows more
// than was measured. Done comes in 0.2 s; a share that goes down, or that was not known before, is
// set at once. The renderer runs it; the app renders only when the share changes.
import { useRef } from "react";

/** The shortest and the longest time, in seconds, to a new share. */
const QUICK = 0.2;
const SLOW = 2;
/** It takes this much longer than the last wait, so that an update a little late finds it still
 *  moving. */
const SLACK = 1.1;

export interface ShareMotion {
  /** `value` held to 0 to 1; undefined while the total is not known. */
  readonly share: number | undefined;
  /** `share` in whole percents, to the nearest, for assistive technology; 100 only at 1. */
  readonly percent: number | undefined;
  /** The seconds it takes to `share`; undefined sets it. */
  readonly seconds: number | undefined;
}

export function useShareMotion(value: number | undefined): ShareMotion {
  const share = value === undefined ? undefined : Math.min(1, Math.max(0, value));

  // The share last given, when it came, and the seconds to it.
  const last = useRef<{ share: number | undefined; at: number; seconds: number | undefined }>({ share, at: performance.now(), seconds: undefined });
  if (share !== last.current.share) {
    const before = last.current.share;
    const at = performance.now();
    const seconds = share === undefined || before === undefined || share < before ? undefined
      : share === 1 ? QUICK
      : Math.min(SLOW, Math.max(QUICK, ((at - last.current.at) / 1000) * SLACK));
    last.current = { share, at, seconds };
  }

  // To the nearest, as an app writes it beside the control: a hundred times 0.58 is 57.999… as a
  // float. Never done before it is.
  const percent = share === undefined ? undefined : share === 1 ? 100 : Math.min(99, Math.round(share * 100));

  return { share, percent, seconds: last.current.seconds };
}
