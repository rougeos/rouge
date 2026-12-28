// What the menu of an app's icon in the bar does (T2301; kit/docs/app-structure.md): the app opened, and
// ended. Both go by the app's id, which is its sandbox's, and need nothing of the app itself.
import { useState } from "react";
import { startApp } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { apps, forceQuit, useSystemValue } from "@rouge-kit/system";
import type { AppMenuRows } from "./appStatusMenu.ts";

//
// Types.
//

export interface AppStatusMenuController {
  /** The app's own rows. (Not read yet: they come with the reader of the apps' menus, T741.) */
  readonly app: AppMenuRows;
  /** The app was told to quit, and still runs. */
  readonly hasQuitFailed: boolean;
  readonly open: () => void;
  readonly quit: () => void;
}

//
// Controller.
//

export const useAppStatusMenu = controller(function useAppStatusMenu(appId: string): AppStatusMenuController {
  const runs = useSystemValue(apps.runs);
  const [hasQuitFailed, setHasQuitFailed] = useState(false);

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
  const quit = async () => {
    setHasQuitFailed(false);
    const starts = runs.kind === "value" ? runs.value.runs.filter((run) => run.id === appId) : [];
    const results = await Promise.all(starts.map((run) => forceQuit(run.start)));
    setHasQuitFailed(results.length === 0 || results.some((result) => result.kind !== "done"));
  };

  return { app: { kind: "none" }, hasQuitFailed, open, quit: () => void quit() };
});
