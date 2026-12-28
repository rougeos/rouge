// What the menu of an app's icon in the bar does (T2301; kit/docs/app-structure.md): the app opened, and
// ended. Both go by the app's id, which is its sandbox's, and need nothing of the app itself.
import { useEffect, useRef, useState } from "react";
import { startApp } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { watchApps, type ToldApps } from "@rouge-kit/shell-feed";
import { apps, forceQuit, useSystemValue } from "@rouge-kit/system";
import type { AppMenuRows } from "./appStatusMenu.ts";

//
// Types.
//

export interface AppStatusMenuController {
  /** The app's own rows. (Not read yet: they come with the reader of the apps' menus, T741.) */
  readonly app: AppMenuRows;
  /** The app had a window on the screen as the menu opened: to end it loses what is not saved there. */
  readonly hasWindow: boolean;
  /** The app was told to quit, and still runs. */
  readonly hasQuitFailed: boolean;
  readonly onMenuOpenChange: (isOpen: boolean) => void;
  readonly open: () => void;
  /** Ends the app, unless a window of it came since the menu opened. */
  readonly quit: () => void;
  /** Ends the app, whatever it has on the screen. */
  readonly quitByForce: () => void;
}

//
// Controller.
//

export const useAppStatusMenu = controller(function useAppStatusMenu(appId: string): AppStatusMenuController {
  const runs = useSystemValue(apps.runs);
  const [hasWindow, setHasWindow] = useState(false);
  const [hasQuitFailed, setHasQuitFailed] = useState(false);
  const told = useRef<ToldApps | undefined>(undefined);
  const isMenuOpen = useRef(false);

  // Where the compositor does not say, there may be one.
  const hasWindowNow = () => told.current === undefined || told.current.apps.some((app) => app.id === appId && app.windows > 0);

  // Not while the menu is open: the row under the pointer would become another.
  const follow = () => {
    if (!isMenuOpen.current) {
      setHasWindow(hasWindowNow());
    }
  };

  useEffect(() => {
    const listen = (now: ToldApps | undefined) => {
      told.current = now;
      follow();
    };
    const watch = watchApps(listen);
    listen(watch.now);
    return watch.stop;
  }, [appId]);

  const open = () => {
    startApp(appId).then(
      ({ kind }) => {
        if (kind !== "started" && kind !== "activated") {
          log(`[bar] an app did not open: ${kind}`);
        }
      },
      (error: Error) => log(`[bar] an app could not be opened: ${error.message}`),
    );
  };

  // Every start of it there is now, as the dock's Force Quit.
  const end = async () => {
    setHasQuitFailed(false);
    const starts = runs.kind === "value" ? runs.value.runs.filter((run) => run.id === appId) : [];
    const results = await Promise.all(starts.map((run) => forceQuit(run.start)));
    setHasQuitFailed(results.length === 0 || results.some((result) => result.kind !== "done"));
  };

  return {
    app: { kind: "none" },
    hasWindow,
    hasQuitFailed,
    onMenuOpenChange: (isOpen) => {
      isMenuOpen.current = isOpen;
      follow();
    },
    open,
    quit: () => {
      if (!hasWindowNow()) {
        void end();
      }
    },
    quitByForce: () => void end(),
  };
});
