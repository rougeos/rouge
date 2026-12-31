// Whether the background moves: while somebody is there, on battery as on the charger (T2837). It would else
// be drawn all night. It stands still a minute after the last thing that was done, with reduced motion, and
// while nobody sees it.
import { useEffect, useState } from "react";
import { controller, useIsMotionReduced } from "@rouge-kit/react";

//
// Types.
//

export interface SceneMotionController {
  readonly isMoving: boolean;
}

//
// Constants.
//

const MOVES_MS = 60_000;

//
// Controller.
//

/** `change`: another number each time something was done. */
export const useSceneMotion = controller(function useSceneMotion(change: number, mayMove: boolean): SceneMotionController {
  const isReduced = useIsMotionReduced();
  const [ended, setEnded] = useState<number>();
  const canMove = mayMove && !isReduced;

  useEffect(() => {
    if (!canMove) {
      return undefined;
    }
    const timer = setTimeout(() => setEnded(change), MOVES_MS);
    return () => clearTimeout(timer);
  }, [change, canMove]);

  return { isMoving: canMove && ended !== change };
});
