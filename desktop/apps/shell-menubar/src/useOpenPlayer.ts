// The app that plays, and the way to it (T2913): the controller of the panel's picture and title. The
// app is the system's finding (the player's `appId`; T825), its name the installed app's. Opening it is
// a press on its icon in the dock (pressApp).
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { useAppStates } from "@rouge-kit/shell-app-states";
import { pressApp } from "@rouge-kit/shell-app-states/press";
import { bringWindow, watchWindows, type ToldWindow } from "@rouge-kit/shell-feed";
import { useAppName } from "./useAppName.ts";

//
// Types.
//

export interface OpenPlayerController {
  /** Undefined where the app is not known: there is nothing to open. */
  readonly appName: string | undefined;
  /** First thing in a press's handler. */
  readonly onOpen: () => void;
}

//
// Constants.
//

const NONE: readonly ToldWindow[] = [];

//
// Controller.
//

export const useOpenPlayer = controller(function useOpenPlayer(appId: string | undefined): OpenPlayerController {
  const { name } = useAppName(appId);
  const { states, focused, ask } = useAppStates();
  const [windows, setWindows] = useState(NONE);

  useEffect(() => {
    const watch = watchWindows(told => setWindows(told ?? NONE));
    setWindows(watch.now ?? NONE);
    return watch.stop;
  }, []);

  return {
    appName: appId === undefined ? undefined : name,
    onOpen: () => {
      if (appId === undefined) {
        return;
      }
      const state = states.find(one => one.appId === appId);
      pressApp(
        {
          id: appId,
          state,
          isInFront: state !== undefined && state.key === focused?.key,
          windows: windows.filter(({ app }) => "id" in app && app.id === appId),
        },
        { by: "bar", onBring: bringWindow, onAsk: ask },
      );
    },
  };
});
