// What the menu of an app's icon in the bar does (T2301; kit/docs/app-structure.md): the app opened, asked to
// quit, and ended. All go by the app's id, which is its sandbox's, and need nothing of the app itself. And the
// app's own rows, which it is asked for as the person opens the menu, and never before.
//
// A Quit of ours quits: an app that only closes its windows and goes on in its icon is then asked to end.
// Which row of ours ends it is decided as the menu is first drawn, and stays until it closes. An app can never
// keep a person from ending it: one that does not answer, or will not end, has Force Quit.
import { useEffect, useRef, useState } from "react";
import { startApp } from "@rouge-kit/apps";
import { controller, launchEnvironment, log } from "@rouge-kit/react";
import { askApps, quitApps, watchApps, watchQuit, type ToldApps } from "@rouge-kit/shell-feed";
import { apps, askToEnd, current, forceQuit, openStatusMenu, useSystemValue, watch, type AppMenuRow, type OpenedStatusMenu, type StatusMenu } from "@rouge-kit/system";

//
// Types.
//

/** The row of ours that ends the app; `none` where a row of the app's own does it. */
export type AppStatusQuitRow = "quit" | "quitByForce" | "none";

export interface AppStatusMenuController {
  /** The app's own rows; none while the menu is closed, or where it has none. */
  readonly app: Pick<StatusMenu, "state" | "rows">;
  /** The open menu can be drawn: the app's rows are here, or late. */
  readonly isReady: boolean;
  /** As it was when the menu was first drawn. */
  readonly quitRow: AppStatusQuitRow;
  /** The app was to be ended, and still runs: until a menu that said so has closed. */
  readonly hasQuitFailed: boolean;
  readonly onMenuOpenChange: (isOpen: boolean) => void;
  readonly open: () => void;
  /** Asks its windows to close, so that it can still ask about what is not saved; ends one that has none. */
  readonly quit: () => void;
  /** Ends the app, whatever it has on the screen. */
  readonly forceQuit: () => void;
  /** Tells the app that a row of its own was chosen, in the opening that these rows are of. */
  readonly press: (row: number) => void;
}

/** What was read of an opening, with the opening itself. */
interface Read extends Pick<StatusMenu, "state" | "rows"> {
  readonly menu?: OpenedStatusMenu;
}

//
// Constants.
//

const NONE: Read = { state: "none", rows: [] };

/** So long an open menu waits for the app's rows, so that it is not seen to grow. Less than a person notices
 *  between a press and what comes of it. */
const WAIT_MS = 100;

/** After so long what a Quit did is judged: the time after which the dock and Task Manager say that one stays
 *  (desktop/compositor, closing.rs, `KEPT`). */
const STAYS_MS = 5000;

/** What a row of an app's own says when it quits the app, `#` standing for the app's name: in English and the
 *  other languages we ship, whichever the app is in. A row is one of these whole or it is not, and where it is
 *  not there is a Quit of ours beside it. */
const QUIT_WORDS = [
  "Quit", "Quit #", "Exit", "Exit #",
  "Beenden", "# beenden", "„#“ beenden",
  "Salir", "Salir de #",
  "Quitter", "Quitter #",
  "Esci", "Esci da #",
  "종료", "# 종료",
  "Sair", "Sair do #", "Encerrar", "Encerrar #",
  "退出", "退出#", "退出 #", "退出“#”",
];

/** Of the app's runs, by their starts: when a Quit row of its own was chosen, that its menu was silent, and that
 *  it would not end when it was asked to. Kept here and not with its item, which an app can have go and come. */
const chosenOwn = new Map<string, number>();
const silent = new Set<string>();
const stayed = new Set<string>();

/** The Quits of ours that are not over, by app: how each is given up. */
const quitting = new Map<string, () => void>();

/** The app's own rows that quit it: at the top of its menu, and ones that can be chosen. */
function quitRowsOf(rows: readonly AppMenuRow[], name: string): readonly number[] {
  const words = new Set(QUIT_WORDS.map((word) => word.replace("#", () => name).toLowerCase()));
  return rows
    .filter((row) => !row.isSeparator && !row.isDisabled && !row.isMenu && row.mark === undefined && words.has(row.title.trim().toLowerCase()))
    .map((row) => row.id);
}

/** After our Quit of an app with a window: once its windows have all closed, and it still runs a while
 *  later, it goes on in its icon alone, and is asked to end. It is given up where a window stays, which the
 *  compositor says (the person said no to the app's question, say), or where one comes back. */
function followQuit(appId: string, starts: readonly string[]): void {
  quitting.get(appId)?.();
  let told: ToldApps | undefined;
  let timer: NodeJS.Timeout | undefined;
  let wasGone = false;
  const runsNow = () => {
    const runs = current(apps.runs);
    return runs.kind === "value" ? starts.filter((start) => runs.value.runs.some((run) => run.start === start)) : starts;
  };
  const stop = () => {
    clearTimeout(timer);
    quitting.delete(appId);
    unwatch.forEach((end) => end());
  };
  const end = () => {
    const still = runsNow();
    stop();
    still.forEach((start) => {
      void askToEnd(start).then(({ kind }) => {
        if (kind !== "done") {
          stayed.add(start);
        }
      });
    });
  };
  const look = () => {
    const app = told?.apps.find((other) => other.id === appId);
    // (A window that waits to be shown is one: a login window closes while the next one loads.)
    const isGone = told !== undefined && (app === undefined || (app.windows === 0 && app.waitingSince === undefined));
    if (isGone) {
      wasGone = true;
      timer ??= setTimeout(end, STAYS_MS);
    } else if (wasGone) {
      stop();
    }
  };
  const listen = watchApps((now) => {
    told = now;
    look();
  });
  const unwatch = [
    listen.stop,
    watchQuit(({ by, word, appId: of }) => {
      if (by === "bar" && (word === "refused" || (word === "kept" && of === appId))) {
        stop();
      }
    }),
    watch(apps.runs, () => {
      if (runsNow().length === 0) {
        stop();
      }
    }),
  ];
  quitting.set(appId, stop);
  told = listen.now;
  look();
}

//
// Controller.
//

export const useAppStatusMenu = controller(function useAppStatusMenu(appId: string, name: string, icon: number): AppStatusMenuController {
  const runs = useSystemValue(apps.runs);
  const [hasQuitFailed, setHasQuitFailed] = useState(false);
  const told = useRef<ToldApps | undefined>(undefined);
  const [app, setApp] = useState(NONE);
  const [drawn, setDrawn] = useState<Pick<AppStatusMenuController, "quitRow" | "hasQuitFailed">>();
  const opened = useRef<{ readonly menu: OpenedStatusMenu; readonly wait: NodeJS.Timeout } | undefined>(undefined);

  useEffect(() => {
    const listen = (now: ToldApps | undefined) => {
      told.current = now;
    };
    const watch = watchApps(listen);
    listen(watch.now);
    return watch.stop;
  }, []);

  const startsNow = () => (runs.kind === "value" ? runs.value.runs.filter((run) => run.id === appId).map((run) => run.start) : []);

  const toldNow = () => told.current?.apps.find((other) => other.id === appId);

  // Where the compositor does not say, there may be one.
  const windowsNow = () => (told.current === undefined ? 1 : (toldNow()?.windows ?? 0));

  /** `read`: the app's menu, unless it is late. */
  const decide = (read: Read | undefined) => {
    const starts = startsNow();
    const isSilent = read ? read.state === "silent" : starts.some((start) => silent.has(start));
    const isStaying = starts.some((start) => stayed.has(start));
    // (A row of the app's own that did not end it is not relied on again.)
    const hasFailedOwn = starts.some((start) => performance.now() - (chosenOwn.get(start) ?? Infinity) >= STAYS_MS);
    const hasOwn = !hasFailedOwn && quitRowsOf(read?.rows ?? [], name).length > 0;
    const quitRow: AppStatusQuitRow = hasQuitFailed || isSilent || isStaying || toldNow()?.answers === false ? "quitByForce" : hasOwn ? "none" : "quit";
    return { quitRow, hasQuitFailed };
  };

  // Once an opening: what comes later moves nothing under the pointer.
  const draw = (read: Read | undefined) => {
    const section = decide(read);
    setDrawn((now) => now ?? section);
  };

  const openMenu = () => {
    closeMenu();
    askApps(appId);
    const wait = setTimeout(() => draw(undefined), WAIT_MS);
    const menu = openStatusMenu(icon, (read) => {
      clearTimeout(wait);
      startsNow().forEach((start) => (read.state === "silent" ? silent.add(start) : silent.delete(start)));
      setApp({ ...read, menu });
      draw(read);
    });
    opened.current = { menu, wait };
  };

  const closeMenu = () => {
    if (opened.current === undefined) {
      return;
    }
    clearTimeout(opened.current.wait);
    opened.current.menu.close();
    opened.current = undefined;
    setApp(NONE);
    // (A failure that came while the menu was open is still to be said.)
    if (drawn?.hasQuitFailed) {
      setHasQuitFailed(false);
    }
    setDrawn(undefined);
  };

  // Its item goes from the bar, or is another icon's.
  useEffect(() => closeMenu, [icon]);

  const open = () => {
    // Wanted again: a Quit that is not over is given up, and it may be asked anew.
    quitting.get(appId)?.();
    startsNow().forEach((start) => stayed.delete(start));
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
    const results = await Promise.all(startsNow().map((start) => forceQuit(start)));
    setHasQuitFailed(results.length === 0 || results.some((result) => result.kind !== "done"));
  };

  return {
    app,
    isReady: drawn !== undefined,
    quitRow: drawn?.quitRow ?? "quit",
    hasQuitFailed: drawn?.hasQuitFailed ?? hasQuitFailed,
    onMenuOpenChange: (isOpen) => {
      if (isOpen) {
        openMenu();
      } else {
        closeMenu();
      }
    },
    open,
    quit: () => {
      if (windowsNow() > 0) {
        followQuit(appId, startsNow());
        quitApps("bar", [appId]);
      } else {
        void end();
      }
    },
    forceQuit: () => {
      quitting.get(appId)?.();
      void end();
    },
    press: (row) => {
      if (app.menu === undefined) {
        return;
      }
      if (quitRowsOf(app.rows, name).includes(row)) {
        startsNow().forEach((start) => chosenOwn.set(start, performance.now()));
      }
      // Most rows open nothing: what is typed next is for the window in front.
      const token = launchEnvironment({ canOpenNothing: true }).then((given) => given.XDG_ACTIVATION_TOKEN);
      void app.menu.press(row, token).then(({ kind }) => {
        if (kind !== "done") {
          log(`[bar] an app was not told of a press in its menu: ${kind}`);
        }
      });
    },
  };
});
