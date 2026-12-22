// What the middle of the bar holds (T555): the controller of BarCenter, the rules of the Desktop
// prototype's useBarCenter (T194) for what this step shows, one system change: Caps Lock.
//
// - Rest: nothing under the bar.
// - A change: the overlay's pill grows out of the bar with it. It stays 2 s after the last change
//   (words), and at least 1 s at rest once out, then goes back.
// - Another change while the pill shows: the same pill, its content changing in place; the time
//   starts again. Never two pills.
//
// Caps Lock is a state on the compositor's feed (shellFeed.ts), the latest only: the first state
// the bar reads is where it starts, not a change, and two presses within one of the feed's lines
// (16 ms) are no change. Without a feed (the canvas, a bar the compositor did not start) nothing
// changes, and nothing shows.
import { useEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { OVERLAY_GROW, OVERLAY_REST_MS, OVERLAY_STAY_WORDS_MS, type SystemChange } from "./overlay.ts";
import { watchCapsLock } from "./shellFeed.ts";

//
// Types.
//

export interface BarCenterController {
  /** The change the pill shows; kept while it goes back, so that its content leaves with it. */
  readonly change: SystemChange | undefined;
  readonly isOverlayShown: boolean;
}

//
// Controller.
//

export const useBarCenter = controller(function useBarCenter(): BarCenterController {
  const [change, setChange] = useState<SystemChange | undefined>(undefined);
  const [isOverlayShown, setOverlayShown] = useState(false);

  useEffect(() => {
    let isShown = false;
    let shownAt = 0;
    let hide: ReturnType<typeof setTimeout> | undefined;
    const show = (next: SystemChange) => {
      const now = Date.now();
      setChange(next);
      if (!isShown) {
        isShown = true;
        shownAt = now;
        setOverlayShown(true);
      }
      clearTimeout(hide);
      const until = Math.max(now + OVERLAY_STAY_WORDS_MS, shownAt + OVERLAY_GROW.duration + OVERLAY_REST_MS);
      hide = setTimeout(() => {
        isShown = false;
        setOverlayShown(false);
      }, until - now);
    };

    let known: boolean | undefined;
    const caps = watchCapsLock(isOn => {
      if (isOn !== undefined && known !== undefined) {
        show({ kind: "capsLock", isOn });
      }
      known = isOn;
    });
    known = caps.now;
    return () => {
      caps.stop();
      clearTimeout(hide);
    };
  }, []);

  return { change, isOverlayShown };
});
