// How the locked screen comes and goes, as the approved look has it (design/lock-screen.md, section 4).
// The compositor alone says how much of the desktop is seen, by a clock of its own: it moves the desktop,
// and fades this program's whole picture over it (desktop/compositor/src/lock_move.rs). What is inside the
// picture moves here, once the stage is told, and nothing waits for it.
//
// While the desktop is open the picture at rest is the move's first one, so that the next lock begins with
// it. Where the screen locks with no move (a sleep, another session), and in every other rest, it is the
// one in place: the compositor shows none from before that.
import { useLayoutEffect, useRef } from "react";
import { controller } from "@rouge-kit/react";
import { LOCKING, SIGN_IN, type LockLeaving } from "@rouge-kit/lock-look";
import type { LockState } from "./lockLine.ts";

//
// Types.
//

export interface LockMoveController {
  /** Undefined: in place, with no move. */
  readonly leaving: LockLeaving | undefined;
}

//
// Constants.
//

const GONE: LockLeaving = { ...SIGN_IN, at: 1, isFadedAround: true };
const GOES: LockLeaving = { ...SIGN_IN, isFadedAround: true };
const COMES: LockLeaving = { ...LOCKING, isFadedAround: true };

//
// Controller.
//

export const useLockMove = controller(function useLockMove({ stage, isResting, hasMoves }: LockState): LockMoveController {
  // Locked by a move, which is told before its flakes have come to rest. Written once a render is
  // committed, so that one React throws away changes nothing.
  const hasCome = useRef(false);
  const isComing = stage === "locking" || (stage === "locked" && !isResting && hasCome.current);
  useLayoutEffect(() => {
    hasCome.current = isComing;
  });

  const leaving = !hasMoves ? undefined : stage === "open" ? GONE : stage === "opening" ? GOES : isComing ? COMES : undefined;
  return { leaving };
});
