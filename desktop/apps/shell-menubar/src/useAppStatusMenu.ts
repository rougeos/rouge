// What the menu of an app's icon in the bar does (T2301; kit/docs/app-structure.md): the app opened, asked to
// quit, and ended. All go by the app's id, which is its sandbox's, and need nothing of the app itself. And the
// app's own rows, which it is asked for as the person opens the menu, and never before.
//
// Which row of ours ends it is decided as the menu is first drawn, and stays until it closes. An app can never
// keep a person from ending it: one that does not answer, or goes on after a Quit, has Force Quit.
import { useEffect, useRef, useState } from "react";
import { startApp } from "@rouge-kit/apps";
import { controller, launchEnvironment, log } from "@rouge-kit/react";
import { askApps, quitApps, watchApps, type ToldApps } from "@rouge-kit/shell-feed";
import { apps, forceQuit, openStatusMenu, useSystemValue, type AppMenuRow, type OpenedStatusMenu, type StatusMenu } from "@rouge-kit/system";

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

/** An app that goes on so long after a Quit, with no question up, did not take it: the time after which the
 *  dock and Task Manager say that one stays (desktop/compositor, closing.rs, `KEPT`). */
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

/** Of the app's runs, by their starts: the last Quit that was chosen, and that its menu was silent. Kept here
 *  and not with its item, which an app can have go and come. */
const tried = new Map<string, { readonly starts: readonly string[]; readonly at: number; readonly windows: number }>();
const silent = new Set<string>();

/** The app's own rows that quit it: at the top of its menu, and ones that can be chosen. */
function quitRowsOf(rows: readonly AppMenuRow[], name: string): readonly number[] {
  const words = new Set(QUIT_WORDS.map((word) => word.replace("#", () => name).toLowerCase()));
  return rows
    .filter((row) => !row.isSeparator && !row.isDisabled && !row.isMenu && row.mark === undefined && words.has(row.title.trim().toLowerCase()))
    .map((row) => row.id);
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
    const before = tried.get(appId);
    // (A record of an earlier run of the app says nothing of this one.)
    const quit = before && (before.starts.length === 0 || before.starts.some((start) => starts.includes(start))) ? before : undefined;
    const isSilent = read ? read.state === "silent" : starts.some((start) => silent.has(start));
    const isOld = quit !== undefined && performance.now() - quit.at >= STAYS_MS;
    // More windows than at the Quit: a question of the app's may be up, and it is not forced.
    const stays = isOld && windowsNow() <= quit.windows;
    // (A row of the app's own that did not end it is not relied on again.)
    const hasOwn = !isOld && quitRowsOf(read?.rows ?? [], name).length > 0;
    const quitRow: AppStatusQuitRow = hasQuitFailed || isSilent || stays || toldNow()?.answers === false ? "quitByForce" : hasOwn ? "none" : "quit";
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
    startApp(appId).then(
      ({ kind }) => {
        if (kind !== "started" && kind !== "activated") {
          log(`[bar] an app did not open: ${kind}`);
        }
      },
      (error: Error) => log(`[bar] an app could not be opened: ${error.message}`),
    );
  };

  const remember = () => {
    const before = tried.get(appId);
    const starts = startsNow();
    const isSameRun = before?.starts.some((start) => starts.includes(start)) === true;
    // The windows as before the first Quit: a question that it brought up is still one more.
    tried.set(appId, { starts, at: performance.now(), windows: isSameRun ? Math.min(before.windows, windowsNow()) : windowsNow() });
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
      remember();
      if (windowsNow() > 0) {
        quitApps("bar", [appId]);
      } else {
        void end();
      }
    },
    forceQuit: () => void end(),
    press: (row) => {
      if (app.menu === undefined) {
        return;
      }
      if (quitRowsOf(app.rows, name).includes(row)) {
        remember();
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
