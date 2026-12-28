// The way from the battery's menu to Settings' page on the battery: the controller of the menu's last
// row. Offered only where Settings is the system's own: an app that a person installed under its id is
// never taken for it.
import { openSettings } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { apps, useSystemValue } from "@rouge-kit/system";

//
// Types.
//

export interface BatterySettingsController {
  readonly isOffered: boolean;
  /** Called first thing in the press's handler. */
  readonly open: () => void;
}

//
// Controller.
//

export const useBatterySettings = controller(function useBatterySettings(): BatterySettingsController {
  const installed = useSystemValue(apps.names);

  return {
    isOffered: installed.kind === "value" && installed.value.apps.get("com.rougeos.Settings")?.isSystem === true,
    open: () => {
      openSettings({ page: "battery" }).then(
        ({ kind }) => {
          if (kind !== "delivered") {
            log("[battery] Settings did not say that it has the request");
          }
        },
        (error: unknown) => log(`[battery] Settings could not be asked to open: ${String(error)}`),
      );
    },
  };
});
