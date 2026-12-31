// The lock as the compositor tells it (lockLine.ts), and what the program says back: that a state is drawn,
// that the button for Return was pressed, and which person was, or the button for somebody else.
import { useEffect, useState } from "react";
import { atRest, controller, surfacesHanded } from "@rouge-kit/react";
import { askForCheck, askForPerson, sayDrawn, watchLock, type LockState } from "./lockLine.ts";

//
// Types.
//

export interface LockController {
  /** Undefined: nothing told yet. */
  readonly state: LockState | undefined;
  /** What is typed is the whole password. */
  readonly submit: () => void;
  /** This person is to come, by the sign-in name; undefined: somebody else, picked at the sign-in screen. */
  readonly choose: (user: string | undefined) => void;
}

//
// Controller.
//

/** `isWhole`: the picture of the state is drawn on every display, for its size. */
export const useLock = controller(function useLock(isWhole: (state: LockState) => boolean): LockController {
  const [state, setState] = useState<LockState>();

  useEffect(() => {
    // At rest nobody sees it, and it is given no more frames: what still moved then, a menu on its way out, would
    // be half way in the first picture that is seen again (T2506). Not while a question for an administrator is
    // seen, over a lock at rest, or goes.
    let hadQuestion = false;
    const { now, stop } = watchLock(next => {
      const hasQuestion = next.question !== undefined;
      if (next.isResting && !hasQuestion && !hadQuestion) {
        atRest(() => setState(next));
      } else {
        setState(next);
      }
      hadQuestion = hasQuestion;
    });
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
