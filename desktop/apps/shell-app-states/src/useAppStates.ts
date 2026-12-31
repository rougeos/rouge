// How each app is: the controller that the menu bar, the dock and a list of apps to force quit read
// (T662; kit/docs/proposals/app-states.md, kit/docs/shell-surfaces.md, "How each app is").
import { controller } from "@rouge-kit/react";
import { useEffect, useState } from "react";
import { askAppState, dismissAppState, endApp, watchAppStates } from "./appStates.ts";
import type { AppState, AppStates } from "./joinAppStates.ts";

export type { AppCondition, AppState } from "./joinAppStates.ts";

//
// Types.
//

export interface AppStatesController {
  /** Every app with a window, or going on without one, or opening, or whose end is told. */
  readonly states: readonly AppState[];
  /** The one whose window has the keyboard. */
  readonly focused: AppState | undefined;
  /** Asks one whether it answers, at a press on its icon or its menu; or every one, once a second while
   *  a list of them is open. */
  readonly ask: (app?: AppState) => void;
  /** Takes away the mark of one that quit unexpectedly, or could not open. */
  readonly dismiss: (app: AppState) => void;
  /** Force Quit. What it had not saved is lost: the person's own word alone. False: it goes on. */
  readonly end: (app: AppState) => Promise<boolean>;
}

//
// Controller.
//

export const useAppStates = controller(function useAppStates(): AppStatesController {
  const [{ states, focused }, setJoined] = useState<Pick<AppStates, "states" | "focused">>({ states: [], focused: undefined });

  useEffect(() => {
    const watch = watchAppStates(setJoined);
    setJoined(watch.now);
    return watch.stop;
  }, []);

  return { states, focused: states.find((state) => state.key === focused), ask: askAppState, dismiss: dismissAppState, end: endApp };
});
