// What a press on an app's icon does (T780), for every part of the desktop that opens an app as the dock
// does: the dock itself, and the picture and title of what plays (T2913).
//
// Its window used last comes forward, a minimized one if it has no other, with its desktop. With none to
// bring it is started, which one that runs takes as "show yourself". One already in front is asked for
// all the same, as its window may cover a dialog of its own that only the compositor knows (T2968); it
// is not started. One still on its way is left alone.
//
// Call it first thing in the press's handler: the window comes in front, with the keyboard, for that press.
import { startApp } from "@rouge-kit/apps";
import { log } from "@rouge-kit/react";
import { sayStarting, type ToldWindow } from "@rouge-kit/shell-feed";
import { noteStart } from "@rouge-kit/shell-launcher/starts";
import type { AppState } from "./joinAppStates.ts";

//
// Types.
//

export interface PressedApp {
  readonly id: string;
  /** What is told of it now: none while it does not run. */
  readonly state: AppState | undefined;
  /** Its window has the keyboard. */
  readonly isInFront: boolean;
  /** Its windows on every desktop, the one used last first. */
  readonly windows: readonly ToldWindow[];
}

export interface PressWays {
  /** Who was pressed, for the log. */
  readonly by: "dock" | "bar";
  readonly onBring: (window: number) => void;
  /** It is asked whether it answers. */
  readonly onAsk: (state: AppState) => void;
}

//
// Press.
//

/** Where it started the app: what to say if nothing comes of that. Else undefined. */
export function pressApp({ id, state, isInFront, windows }: PressedApp, { by, onBring, onAsk }: PressWays): (() => void) | undefined {
  /** False: no window of it is told of. */
  const bring = () => {
    const last = windows.find(({ isMinimized }) => !isMinimized) ?? windows[0];
    if (last !== undefined) {
      onBring(last.window);
    }
    return last !== undefined;
  };

  const start = () => {
    const notOpened = sayStarting();
    // One with a window is only asked to come forward: with no bus name, a second copy would open.
    const started = startApp(id, { isAlreadyRunning: state !== undefined && state.windows > 0 });
    noteStart(id, started);
    started.then(
      ({ kind }) => {
        if (kind !== "started" && kind !== "activated") {
          log(`[${by}] an app did not open: ${kind}`);
          // (One that did not answer in time may still open.)
          if (kind !== "noAnswer") {
            notOpened();
          }
        }
      },
      (error: Error) => {
        log(`[${by}] an app could not be started: ${error.message}`);
        notOpened();
      },
    );
    return notOpened;
  };

  switch (state?.condition) {
    case "open":
      onAsk(state);
      // (One with no window opens one, as it is started.)
      return bring() || isInFront ? undefined : start();
    case "opening":
      return undefined;
    case "takingLong":
    case "notAnswering":
      onAsk(state);
      bring();
      return undefined;
    default:
      // It does not run, or how its last start ended is all that is left of it.
      return start();
  }
}
