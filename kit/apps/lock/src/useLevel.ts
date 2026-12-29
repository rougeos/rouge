// What a key for the volume, the brightness or the keyboard's light has just made of it, for the locked
// screen's pill: shown for as long as in the bar, and gone at once when nobody sees the screen.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { overlayStay, type SystemChange } from "@rouge-kit/shell-menubar/overlay";
import { watchLevel } from "./lockLine.ts";

//
// Types.
//

export interface LevelController {
  /** The last change: the pill still has it while it goes. */
  readonly change: SystemChange | undefined;
  readonly isShown: boolean;
}

//
// Controller.
//

export const useLevel = controller(function useLevel(isResting: boolean): LevelController {
  const [change, setChange] = useState<SystemChange>();
  const [isShown, setShown] = useState(false);

  // Followed at rest too, when none comes: the key that lights the screen may be the one that changes it.
  useEffect(() => {
    let over: ReturnType<typeof setTimeout> | undefined;
    const stop = watchLevel(next => {
      setChange(next);
      setShown(true);
      clearTimeout(over);
      over = setTimeout(() => setShown(false), overlayStay(next));
    });
    return () => {
      stop();
      clearTimeout(over);
    };
  }, []);

  useEffect(() => {
    if (isResting) {
      setShown(false);
    }
  }, [isResting]);

  return { change, isShown };
});
