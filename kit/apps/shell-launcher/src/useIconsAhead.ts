// The icons of all the apps, read before they are shown: the launcher's controller of its icons
// (kit/docs/app-structure.md; kit/docs/proposals/launcher.md, "Kept warm").
//
// They are read while nobody sees the panel, the shown page's first. At the key it has what was read by
// then, and what is still missing is read as it is shown. The grid and the results draw one picture of
// each app, so it is decoded once (app-icons.ts, `decodedSide`).
import { useEffect } from "react";
import { readAppIconsAhead } from "@rouge-kit/components";
import { controller, useDisplayScale } from "@rouge-kit/react";
import { watchLauncher } from "@rouge-kit/shell-feed";
import { ICON_SIZE } from "./iconSize.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Constants.
//

/** The first reading waits this long, in milliseconds: until the panel is drawn and could be shown, which
 *  nothing tells the program. That takes the most where the graphics driver has nothing kept (T1046). */
const FIRST_AFTER = 1000;

//
// Controller.
//

export const useIconsAhead = controller(function useIconsAhead(apps: readonly LauncherApp[] | undefined): void {
  const scale = useDisplayScale();

  useEffect(() => {
    if (!apps) {
      return;
    }
    let stopReading = () => {};
    const read = () => {
      stopReading = readAppIconsAhead("launcher", apps.flatMap(({ icon }) => icon ?? []), ICON_SIZE, scale);
    };
    const { now, stop } = watchLauncher(event => {
      clearTimeout(first);
      stopReading();
      if (event === "closed") {
        read();
      }
    });
    const first = setTimeout(() => now === "closed" && read(), FIRST_AFTER);
    return () => {
      clearTimeout(first);
      stopReading();
      stop();
    };
  }, [apps, scale]);
});
