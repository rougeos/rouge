// The way from the battery's menu to Settings, which has a page on the battery: the controller of the
// menu's last row. Offered only where Settings is installed. Settings opens on the page it showed last,
// which is the battery's unless the person chose another.
import { startApp } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { noteStart } from "@rouge-kit/shell-launcher/starts";
import { apps, useSystemValue } from "@rouge-kit/system";

//
// Types.
//

export interface BatterySettingsController {
  readonly isOffered: boolean;
  readonly open: () => void;
}

//
// Constants.
//

const SETTINGS = "com.rougeos.Settings";

//
// Controller.
//

export const useBatterySettings = controller(function useBatterySettings(): BatterySettingsController {
  const installed = useSystemValue(apps.names);

  return {
    isOffered: installed.kind === "value" && installed.value.apps.has(SETTINGS),
    open: () => {
      const started = startApp(SETTINGS);
      noteStart(SETTINGS, started);
      started.then(
        ({ kind }) => {
          if (kind !== "started" && kind !== "activated") {
            log(`[battery] Settings did not open: ${kind}`);
          }
        },
        (error: Error) => log(`[battery] Settings could not be started: ${error.message}`),
      );
    },
  };
});
