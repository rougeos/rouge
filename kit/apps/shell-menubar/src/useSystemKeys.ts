// The system keys and Caps Lock, from the compositor's feed to the one piece that takes them
// (T555; shellFeed.ts): the controller of what the middle of the bar shows (the overlay of a
// system change, kit/docs/proposals/bar-center-piece.md). The compositor keeps these keys from
// every app while the bar declares `takesSystemKeys`; a key pressed while the bar is not running
// is lost, and nothing else changes the levels.
import { controller } from "@rouge-kit/react";
import { useEffect, useRef, useState } from "react";
import { watchCapsLock, watchSystemKeys, type SystemKey } from "./shellFeed.ts";

export type { SystemKey, SystemKeyName } from "./shellFeed.ts";

//
// Types.
//

export interface SystemKeysController {
  /** Caps Lock is on; undefined when the bar cannot know (no feed). */
  readonly isCapsLockOn: boolean | undefined;
}

//
// Controller.
//

/** `onKey` is called for each system key, in order, a held level's repeats included. */
export const useSystemKeys = controller(function useSystemKeys(onKey: (key: SystemKey) => void): SystemKeysController {
  const [isCapsLockOn, setIsCapsLockOn] = useState<boolean | undefined>(undefined);
  const latestOnKey = useRef(onKey);
  latestOnKey.current = onKey;

  useEffect(() => {
    const caps = watchCapsLock(setIsCapsLockOn);
    setIsCapsLockOn(caps.now);
    const stopKeys = watchSystemKeys((key) => latestOnKey.current(key));
    return () => {
      caps.stop();
      stopKeys();
    };
  }, []);

  return { isCapsLockOn };
});
