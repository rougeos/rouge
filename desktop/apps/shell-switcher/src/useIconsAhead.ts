// Every app's icon, read before a choice shows it, so that the row never comes without them.
import { useEffect } from "react";
import { readAppIconsAhead } from "@rouge-kit/components";
import { controller, useDisplayScale } from "@rouge-kit/react";
import { apps as installedApps, useSystemValue } from "@rouge-kit/system";

//
// Constants.
//

/** The reading waits this long, in milliseconds: the desktop's first pictures come first. */
const AFTER = 2000;

/** The largest size an icon has in the row, in points: a face of 72 and the margin that the drawn
 *  icons keep in their file. Every size the row draws is decoded as this one is. */
const ICON_SIDE = 87;

//
// Controller.
//

export const useIconsAhead = controller(function useIconsAhead(): void {
  const installed = useSystemValue(installedApps.names);
  const scale = useDisplayScale();

  useEffect(() => {
    if (installed.kind !== "value") {
      return;
    }
    let stop = () => {};
    const timer = setTimeout(() => {
      stop = readAppIconsAhead("switcher", [...installed.value.icons.values()], ICON_SIDE, scale);
    }, AFTER);
    return () => {
      clearTimeout(timer);
      stop();
    };
  }, [installed, scale]);
});
