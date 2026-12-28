// The lock as the compositor tells it (lockLine.ts), and what the program says back: that a state is drawn,
// that the button for Return was pressed, and at the sign-in screen which person was.
import { useEffect, useState } from "react";
import { controller, surfacesHanded } from "@rouge-kit/react";
import { askForCheck, askForPerson, sayDrawn, watchLock, type LockState } from "./lockLine.ts";

//
// Types.
//

export interface LockController {
  /** Undefined: nothing told yet. */
  readonly state: LockState | undefined;
  /** What is typed is the whole password. */
  readonly submit: () => void;
  /** At the sign-in screen: this person is to sign in, by the sign-in name. */
  readonly choose: (user: string) => void;
}

//
// Controller.
//

/** `isWhole`: the picture of the state is drawn on every display, for its size. */
export const useLock = controller(function useLock(isWhole: (state: LockState) => boolean): LockController {
  const [state, setState] = useState<LockState>();

  useEffect(() => {
    const { now, stop } = watchLock(setState);
    setState(now);
    return stop;
  }, []);

  const drawn = state && isWhole(state) ? state.number : undefined;
  useEffect(() => {
    if (drawn === undefined) {
      return;
    }
    // Not handed over: another state is on its way, or the compositor shows its cover.
    void surfacesHanded().then(({ isHanded }) => {
      if (isHanded) {
        sayDrawn(drawn);
      }
    });
  }, [drawn]);

  return { state, submit: askForCheck, choose: askForPerson };
});
