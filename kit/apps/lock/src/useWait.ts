// How long until the next password can be tried. It is counted by the minute, on the clock's own tick, and
// by the second in the last minute.
import { useEffect, useReducer } from "react";
import { readFileSync } from "node:fs";
import { controller } from "@rouge-kit/react";
import { onMinute } from "@rouge-kit/system";

//
// Types.
//

export interface WaitController {
  /** In seconds, 1 or more. Undefined: no wait, it is over, or nobody can see it: what a sleep leaves on
   *  the screen has no time in it that is old at the wake. */
  readonly left: number | undefined;
}

//
// Constants.
//

const COUNTED_S = 60;

/** The seconds since the computer started, its sleeps included. */
function sinceStart(): number | undefined {
  try {
    const seconds = Number.parseFloat(readFileSync("/proc/uptime", "utf8"));
    return Number.isFinite(seconds) ? seconds : undefined;
  } catch {
    return undefined;
  }
}

//
// Controller.
//

/** `until`: in seconds since the computer started. `isShown`: somebody can see it. */
export const useWait = controller(function useWait(until: number | undefined, isShown: boolean): WaitController {
  const [, drawAgain] = useReducer((n: number) => n + 1, 0);

  useEffect(() => {
    if (until === undefined || !isShown) {
      return undefined;
    }
    let timer: ReturnType<typeof setTimeout> | undefined;
    const next = () => {
      const now = sinceStart();
      if (now === undefined || now >= until) {
        return;
      }
      const left = until - now;
      // To the last minute, and in it to the next whole second; the last of them is the wait's end.
      timer = setTimeout(() => {
        drawAgain();
        next();
      }, 1000 * (left > COUNTED_S ? left - COUNTED_S : left - Math.ceil(left) + 1) + 20);
    };
    next();
    const stop = onMinute(drawAgain);
    return () => {
      clearTimeout(timer);
      stop();
    };
  }, [until, isShown]);

  const now = until === undefined || !isShown ? undefined : sinceStart();
  return { left: until === undefined || now === undefined || now >= until ? undefined : Math.ceil(until - now) };
});
