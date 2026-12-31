// What the menu under the app's name in the bar acts on (T2537; kit/docs/app-structure.md): the window in front, and
// who the compositor says that it is. Never the app's name or the id that its window claims.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { hideApps, leaveFullScreen, quitApps, showHiddenApps, watchApps, watchFrontWindow, type FrontWindow } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface AppNameMenuController {
  /** The compositor's number for the window in front; undefined: none is, or it is not told. */
  readonly window: number | undefined;
  /** That window is over the whole of its screen. */
  readonly isFullScreen: boolean;
  /** It can be asked to quit: a program in no unit of its own has no id to name in the order. */
  readonly canQuit: boolean;
  readonly onHide: () => void;
  readonly onHideOthers: () => void;
  readonly onShowAll: () => void;
  readonly onQuit: () => void;
  readonly onLeaveFullScreen: () => void;
}

//
// Controller.
//

export const useAppNameMenu = controller(function useAppNameMenu(): AppNameMenuController {
  const [window, setWindow] = useState<number | undefined>(undefined);
  const [isFullScreen, setIsFullScreen] = useState(false);
  const [id, setId] = useState<string | undefined>(undefined);

  useEffect(() => {
    const follow = (told: FrontWindow | undefined) => {
      setWindow(told?.window);
      setIsFullScreen(told?.isFullScreen === true);
    };
    const front = watchFrontWindow(follow);
    follow(front.now);
    const apps = watchApps((told) => setId(told?.focus && "id" in told.focus ? told.focus.id : undefined));
    setId(apps.now?.focus && "id" in apps.now.focus ? apps.now.focus.id : undefined);
    return () => {
      front.stop();
      apps.stop();
    };
  }, []);

  return {
    window,
    isFullScreen,
    canQuit: id !== undefined,
    onHide: () => {
      if (window !== undefined) {
        hideApps("app", window);
      }
    },
    onHideOthers: () => {
      if (window !== undefined) {
        hideApps("others", window);
      }
    },
    onShowAll: showHiddenApps,
    onLeaveFullScreen: () => {
      if (window !== undefined) {
        leaveFullScreen(window);
      }
    },
    onQuit: () => {
      if (id !== undefined) {
        quitApps("bar", [id]);
      }
    },
  };
});
