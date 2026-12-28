// What the menu of an app's icon in the bar does (T2301; kit/docs/app-structure.md): the app opened, and
// ended. Both go by the app's id, which is its sandbox's, and need nothing of the app itself. And the app's
// own rows, which it is asked for as the person opens the menu, and never before.
import { useEffect, useRef, useState } from "react";
import { startApp } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { watchApps, type ToldApps } from "@rouge-kit/shell-feed";
import { apps, forceQuit, openStatusMenu, useSystemValue, type OpenedStatusMenu, type StatusMenu } from "@rouge-kit/system";

//
// Types.
//

export interface AppStatusMenuController {
  /** The app's own rows; none while the menu is closed, or where it has none. */
  readonly app: Pick<StatusMenu, "state" | "rows">;
  /** The open menu can be drawn: the app's rows are here, or late. */
  readonly isReady: boolean;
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
  /** Tells the app that a row of its own was chosen. */
  readonly press: (row: number) => void;
}

//
// Constants.
//

const NONE = { state: "none", rows: [] } as const;

/** So long an open menu waits for the app's rows, so that it is not seen to grow. Less than a person notices
 *  between a press and what comes of it. */
const WAIT_MS = 100;

//
// Controller.
//

export const useAppStatusMenu = controller(function useAppStatusMenu(appId: string, icon: number): AppStatusMenuController {
  const runs = useSystemValue(apps.runs);
  const [hasWindow, setHasWindow] = useState(false);
  const [hasQuitFailed, setHasQuitFailed] = useState(false);
  const told = useRef<ToldApps | undefined>(undefined);
  const isMenuOpen = useRef(false);
  const [app, setApp] = useState<AppStatusMenuController["app"]>(NONE);
  const [isReady, setIsReady] = useState(false);
  const opened = useRef<{ readonly menu: OpenedStatusMenu; readonly wait: NodeJS.Timeout } | undefined>(undefined);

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

  const openMenu = () => {
    const wait = setTimeout(() => setIsReady(true), WAIT_MS);
    const menu = openStatusMenu(icon, (read) => {
      clearTimeout(wait);
      setApp(read);
      setIsReady(true);
    });
    opened.current = { menu, wait };
  };

  // (Told as the item goes from the bar too, with its menu open.)
  const closeMenu = () => {
    clearTimeout(opened.current?.wait);
    opened.current?.menu.close();
    opened.current = undefined;
    setApp(NONE);
    setIsReady(false);
  };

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
    app,
    isReady,
    hasWindow,
    hasQuitFailed,
    onMenuOpenChange: (isOpen) => {
      isMenuOpen.current = isOpen;
      follow();
      if (isOpen) {
        openMenu();
      } else {
        closeMenu();
      }
    },
    open,
    quit: () => {
      if (!hasWindowNow()) {
        void end();
      }
    },
    quitByForce: () => void end(),
    press: (row) => {
      void opened.current?.menu.press(row).then(({ kind }) => {
        if (kind !== "done") {
          log(`[bar] an app was not told of a press in its menu: ${kind}`);
        }
      });
    },
  };
});
