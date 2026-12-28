// Every app's icon, read before a choice shows it, so that the row never comes without them.
import { useEffect } from "react";
import { readAppIconsAhead } from "@rouge-kit/components";
import { controller, useDisplayScale } from "@rouge-kit/react";
import { apps as installedApps, useSystemValue } from "@rouge-kit/system";
import { ICON_SIDE } from "./iconSide.ts";

//
// Constants.
//

/** The reading waits this long, in milliseconds: the desktop's first pictures come first. */
const AFTER = 2000;

//
// Controller.
//

export const useIconsAhead = controller(function useIconsAhead(): void {
  const installed = useSystemValue(installedApps.names);
  const side = Math.ceil(ICON_SIDE * useDisplayScale());

  useEffect(() => {
    if (installed.kind !== "value") {
      return;
    }
    let stop = () => {};
    const timer = setTimeout(() => {
      stop = readAppIconsAhead([...installed.value.icons.values()], side);
    }, AFTER);
    return () => {
      clearTimeout(timer);
      stop();
    };
  }, [installed, side]);
});
