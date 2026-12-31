// The dock's apps and what a press on one does: its controller of the apps (kit/docs/app-structure.md).
//
// That an app opens, how long it has, and that it does not answer come from the compositor and the service
// manager (useAppStates). Of a press only the last start is kept, to say that nothing came of it (T2848).
import { useEffect, useMemo, useRef, useState } from "react";
import { startApp } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { useAppStates } from "@rouge-kit/shell-app-states";
import { leaveDock, openLauncher, quitApps, sayStarting, showDock } from "@rouge-kit/shell-feed";
import { noteStart } from "@rouge-kit/shell-launcher/starts";
import { apps as installedApps, useSystemValue } from "@rouge-kit/system";
import { canMove, dockRow, hasEnded, minimizedWindows, type DockApp, type DockCondition, type DockWindow } from "./dockRow.ts";
import { useDockSettings } from "./useDockSettings.ts";
import { useDockWindows } from "./useDockWindows.ts";

//
// Types.
//

export interface DockAppsController {
  /** In their order. Undefined until the installed apps are known, and which of them are kept. */
  readonly apps: readonly DockApp[] | undefined;
  readonly minimized: readonly DockWindow[];
  /** The name of the app whose window is moved from the dock now. */
  readonly movingApp: string | undefined;
  readonly onLauncher: () => void;
  readonly onPress: (app: DockApp) => void;
  /** Its menu opens: it is asked whether it answers. */
  readonly onAsk: (app: DockApp) => void;
  /** A window comes forward, by its number. */
  readonly onBring: (window: number) => void;
  /** Its window used last that can be moved is, by the pointer and the arrow keys. */
  readonly onMove: (app: DockApp) => void;
  readonly onKeep: (app: DockApp, isKept: boolean) => void;
  /** Takes away the mark of one that ended. */
  readonly onDismiss: (app: DockApp) => void;
  /** Its windows are asked to close, and what is not saved has the app's own question. One with no window is
   *  ended. */
  readonly onQuit: (app: DockApp) => void;
  /** What the app had not saved is lost: the person's own word alone. */
  readonly onForceQuit: (app: DockApp) => void;
}

//
// Constants.
//

/** The image's apps are known first and the others a moment later: the dock waits this long for them,
 *  so that it comes whole. */
const PATIENCE_MS = 1000;

/** How an app is that ended before it showed a window. */
const NOT_OPENED: ReadonlySet<DockCondition> = new Set(["unopened", "unasked", "changed"]);

//
// Controller.
//

export const useDockApps = controller(function useDockApps(isHiding: boolean): DockAppsController {
  const { isRead, kept, onKeep } = useDockSettings();
  const installed = useSystemValue(installedApps.names);
  const { states, focused, ask, dismiss, end } = useAppStates();
  const { windows, onBring, onMove } = useDockWindows();
  const [hasWaited, setHasWaited] = useState(false);

  useEffect(() => {
    const timer = setTimeout(() => setHasWaited(true), PATIENCE_MS);
    return () => clearTimeout(timer);
  }, []);

  const names = isRead && installed.kind === "value" && (installed.value.isWhole || hasWaited) ? installed.value : undefined;
  const apps = useMemo(() => names && dockRow(kept, names, states, focused, windows), [kept, names, states, focused, windows]);

  const minimized = useMemo(() => (names ? minimizedWindows(names, windows) : []), [names, windows]);

  // One that hides is shown for a moment as an app gets its mark: whoever opened it from elsewhere would
  // hear nothing. Not for a mark that is there as the dock is first drawn.
  const marked = useRef<ReadonlySet<string> | undefined>(undefined);
  useEffect(() => {
    if (!apps) {
      return;
    }
    const before = marked.current;
    marked.current = new Set(apps.filter(({ condition }) => hasEnded(condition)).map(({ id }) => id));
    if (isHiding && before && [...marked.current].some(id => !before.has(id))) {
      showDock();
    }
  }, [apps, isHiding]);

  // The one started last, for the case that it ends before its window: the start itself was answered well.
  const starting = useRef<{ readonly id: string; was: DockCondition; readonly notOpened: () => void }>(undefined);
  useEffect(() => {
    const last = starting.current;
    const is = last && apps?.find(({ id }) => id === last.id)?.condition;
    if (last && is && is !== last.was) {
      last.was = is;
      if (NOT_OPENED.has(is)) {
        last.notOpened();
      }
    }
  }, [apps]);

  const onAsk = ({ state }: DockApp) => {
    if (state !== undefined) {
      ask(state);
    }
  };

  const start = ({ id, state, condition }: DockApp) => {
    const notOpened = sayStarting();
    starting.current = { id, was: condition, notOpened };
    // One with a window is only asked to come forward: with no bus name, a second copy would open.
    const started = startApp(id, { isAlreadyRunning: state !== undefined && state.windows > 0 });
    noteStart(id, started);
    started.then(
      ({ kind }) => {
        if (kind !== "started" && kind !== "activated") {
          log(`[dock] an app did not open: ${kind}`);
          // (One that did not answer in time may still open.)
          if (kind !== "noAnswer") {
            notOpened();
          }
        }
      },
      (error: Error) => {
        log(`[dock] an app could not be started: ${error.message}`);
        notOpened();
      },
    );
  };

  /** Its window used last, whoever made the app; a minimized one if it has no other. False: none is
   *  told of. */
  const bring = ({ windows }: DockApp) => {
    const last = windows.find(({ isMinimized }) => !isMinimized) ?? windows[0];
    if (last !== undefined) {
      onBring(last.window);
    }
    return last !== undefined;
  };

  const forceQuit = ({ state }: DockApp) => {
    if (state !== undefined) {
      void end(state).then(isOver => {
        if (!isOver) {
          log("[dock] an app goes on after it was ended");
        }
      });
    }
  };

  const press = (app: DockApp) => {
    switch (app.condition) {
      case "closed":
      case "ended":
      case "unopened":
      case "unasked":
      case "changed":
        return start(app);
      case "running":
        onAsk(app);
        // (One with no window opens one, as it is started.)
        return app.isInFront || bring(app) ? undefined : start(app);
      case "starting":
        return undefined;
      case "late":
      case "stuck":
        onAsk(app);
        bring(app);
    }
  };

  return {
    apps,
    minimized,
    movingApp: apps?.find(app => app.windows.some(({ isMoving }) => isMoving))?.name,
    onLauncher: () => {
      openLauncher();
      leaveDock();
    },
    // What opens or comes forward takes the keyboard with it, where the dock was brought it (T2613).
    onPress: app => {
      press(app);
      leaveDock();
    },
    onAsk,
    onBring: window => {
      onBring(window);
      leaveDock();
    },
    onMove: ({ windows }) => {
      const last = windows.find(canMove);
      if (last !== undefined) {
        onMove(last.window);
        leaveDock();
      }
    },
    onKeep: ({ id }, isKept) => onKeep(id, isKept),
    onDismiss: ({ state }) => {
      if (state !== undefined) {
        dismiss(state);
      }
    },
    onQuit: app => {
      if (app.windows.length > 0 || (app.state?.windows ?? 0) > 0) {
        // Nothing is waited for: a window whose question is answered with no stays, and its app with it.
        quitApps("dock", [app.id]);
      } else if (!app.isSystem) {
        // As Quit at its icon in the menu bar: there is no window that could ask.
        forceQuit(app);
      }
      leaveDock();
    },
    onForceQuit: app => {
      forceQuit(app);
      leaveDock();
    },
  };
});
