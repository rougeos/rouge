// Whether the compositor shows the launcher and what it is to show, and having it put away: the launcher
// surface's controller (kit/docs/app-structure.md).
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
//
// At the key of the list of shortcuts the compositor shows the panel once it is told that the list is drawn, or
// 50 ms later as it is. So the list is drawn once the menus it is made of are read, and an app that is slow to
// say them is not waited for.
import { useCallback, useEffect, useState } from "react";
import { controller, surfacesHanded } from "@rouge-kit/react";
import {
  goToLauncherView, sayLauncherDrawn, watchLauncher, watchLauncherView, type LauncherEvent, type LauncherView, type ToldLauncherView,
} from "@rouge-kit/shell-feed";
import { onceFrontIsRead } from "./frontMenus.ts";

//
// Types.
//

export interface LauncherSurfaceController {
  /** The compositor keeps the panel off the screen until its key. */
  readonly isKept: boolean;
  /** The panel may be shown. */
  readonly isReady: boolean;
  readonly view: LauncherView;
  readonly close: () => void;
  /** Has the panel show this. Undefined where the compositor knows of the apps only. */
  readonly goTo: ((view: LauncherView) => void) | undefined;
}

//
// Constants.
//

/** How long the list waits for the menus of the app in front, in milliseconds. */
const READ_WITHIN = 20;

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

  const [told, setTold] = useState<ToldLauncherView | undefined>(undefined);
  useEffect(() => {
    let stopWaiting = () => {};
    const see = (next: ToldLauncherView) => {
      stopWaiting();
      if (next.view === "shortcuts") {
        stopWaiting = onceFrontIsRead(READ_WITHIN, () => setTold(next));
      } else {
        setTold(next);
      }
    };
    const { now, stop } = watchLauncherView(see);
    if (now !== undefined) {
      see(now);
    }
    return () => {
      stopWaiting();
      stop();
    };
  }, []);

  useEffect(() => {
    let isCurrent = true;
    if (told && isKept) {
      void surfacesHanded().then(({ isHanded }) => {
        if (isHanded && isCurrent) {
          sayLauncherDrawn(told.number);
        }
      });
    }
    return () => {
      isCurrent = false;
    };
  }, [told, isKept]);

  const close = useCallback(() => setIsReady(false), []);

  return { isKept, isReady, view: told?.view ?? "apps", close, goTo: told && goToLauncherView };
});
