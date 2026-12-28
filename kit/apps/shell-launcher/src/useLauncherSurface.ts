// Whether the compositor shows the launcher, and having it put away: the launcher surface's
// controller (kit/docs/app-structure.md).
//
// The compositor shows the panel and says so on its feed after the fact. The launcher can only ask
// for it to go: its surface asks for no keyboard, on the same connection as everything else it asks,
// so that what it asked before is done before. Once the feed says that it is gone, it is ready for
// the next time.
//
// One thread draws all of the program's surfaces, and a first picture can take most of a second
// where the graphics driver has nothing kept (T1046). So the panel, which nobody sees yet, is made
// once the display server has the program's first pictures, the bar's among them. Not once they are on
// the screen: one that the compositor keeps off it never is, and the panel would be made only at its
// key (T2487).
import { useCallback, useEffect, useState } from "react";
import { controller, surfacesHanded } from "@rouge-kit/react";
import { watchLauncher, type LauncherEvent } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface LauncherSurfaceController {
  /** The compositor keeps the panel off the screen until its key. */
  readonly isKept: boolean;
  /** The panel may be shown. */
  readonly isReady: boolean;
  readonly close: () => void;
}

//
// Controller.
//

export const useLauncherSurface = controller(function useLauncherSurface(): LauncherSurfaceController {
  const [isKept, setIsKept] = useState(false);
  const [isReady, setIsReady] = useState(true);

  useEffect(() => {
    let isMounted = true;
    let isAsked = false;
    const keep = () => {
      if (!isAsked) {
        isAsked = true;
        void surfacesHanded().then(() => isMounted && setIsKept(true));
      }
    };
    const see = (event: LauncherEvent) => {
      // "wanted": the key found no panel ready, so this may not wait for a "closed" that came before,
      // nor for a bar that does not come.
      if (event !== "opened") {
        setIsReady(true);
      }
      if (event === "wanted") {
        setIsKept(true);
      } else {
        keep();
      }
    };
    const { now, stop } = watchLauncher(see);
    if (now !== undefined) {
      keep();
    }
    return () => {
      isMounted = false;
      stop();
    };
  }, []);

  const close = useCallback(() => setIsReady(false), []);

  return { isKept, isReady, close };
});
