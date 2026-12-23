// Whether the compositor shows the launcher, and having it put away: the launcher surface's
// controller (kit/docs/app-structure.md).
//
// The compositor shows the panel and says so on its feed after the fact. The launcher can only ask
// for it to go: its surface asks for no keyboard, on the same connection as everything else it asks,
// so that what it asked before is done before. Once the feed says that it is gone, it is ready for
// the next time.
import { useCallback, useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { watchLauncher, type LauncherEvent } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface LauncherSurfaceController {
  /** The compositor keeps the panel off the screen until its key. */
  readonly isKept: boolean;
  /** The panel may be shown. */
  readonly isReady: boolean;
  /** How many times it went off the screen. */
  readonly closings: number;
  readonly close: () => void;
}

//
// Controller.
//

export const useLauncherSurface = controller(function useLauncherSurface(): LauncherSurfaceController {
  const [isKept, setIsKept] = useState(false);
  const [isReady, setIsReady] = useState(true);
  const [closings, setClosings] = useState(0);

  useEffect(() => {
    const see = (event: LauncherEvent) => {
      if (event === "closed") {
        setClosings(n => n + 1);
      }
      // "wanted": the key found no panel ready, so this may not wait for a "closed" that came before.
      if (event !== "opened") {
        setIsReady(true);
      }
      setIsKept(true);
    };
    const { now, stop } = watchLauncher(see);
    setIsKept(now !== undefined);
    return stop;
  }, []);

  const close = useCallback(() => setIsReady(false), []);

  return { isKept, isReady, closings, close };
});
