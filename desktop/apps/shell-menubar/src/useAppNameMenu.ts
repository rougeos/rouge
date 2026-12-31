// What the menu under the app's name in the bar acts on (T2537; kit/docs/app-structure.md): the window in front, and
// who the compositor says that it is. Never the app's name or the id that its window claims.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { hideApps, quitApps, showHiddenApps, watchApps, watchFrontWindow } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface AppNameMenuController {
  /** The compositor's number for the window in front; undefined: none is, or it is not told. */
  readonly window: number | undefined;
  /** It can be asked to quit: a program in no unit of its own has no id to name in the order. */
  readonly canQuit: boolean;
  readonly onHide: () => void;
  readonly onHideOthers: () => void;
  readonly onShowAll: () => void;
  readonly onQuit: () => void;
}

//
// Controller.
//

export const useAppNameMenu = controller(function useAppNameMenu(): AppNameMenuController {
  const [window, setWindow] = useState<number | undefined>(undefined);
  const [id, setId] = useState<string | undefined>(undefined);

  useEffect(() => {
    const front = watchFrontWindow((told) => setWindow(told?.window));
    setWindow(front.now?.window);
    const apps = watchApps((told) => setId(told?.focus && "id" in told.focus ? told.focus.id : undefined));
    setId(apps.now?.focus && "id" in apps.now.focus ? apps.now.focus.id : undefined);
    return () => {
      front.stop();
      apps.stop();
    };
  }, []);

  return {
    window,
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
    onQuit: () => {
      if (id !== undefined) {
        quitApps("bar", [id]);
      }
    },
  };
});
