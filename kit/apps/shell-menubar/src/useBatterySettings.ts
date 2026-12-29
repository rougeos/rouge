// The way from the battery's menu to Settings' page on the battery: the controller of the menu's last
// row, offered only where the computer has Settings.
import { openSettings } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { useHasSettings } from "@rouge-kit/shell-controls/useHasSettings";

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
  return {
    isOffered: useHasSettings(),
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
