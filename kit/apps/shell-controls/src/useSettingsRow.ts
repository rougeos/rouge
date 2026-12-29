// The way from a menu of the desktop to one page of Settings: the controller of the menu's last row,
// offered only where the computer has Settings and Settings has the page, so that no row opens a
// wrong one.
import { BUILT_SETTINGS_PAGES, openSettings, type SettingsPage } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { useHasSettings } from "./useHasSettings.ts";

//
// Types.
//

export interface SettingsRowController {
  readonly isOffered: boolean;
  /** Called first thing in the press's handler. */
  readonly open: () => void;
}

//
// Controller.
//

export const useSettingsRow = controller(function useSettingsRow(page: SettingsPage["page"]): SettingsRowController {
  const hasSettings = useHasSettings();
  return {
    isOffered: hasSettings && BUILT_SETTINGS_PAGES.some((built) => built === page),
    open: () => {
      openSettings({ page }).then(
        ({ kind }) => {
          if (kind !== "delivered") {
            log(`[settings row] Settings did not say that it has the request for ${page}`);
          }
        },
        (error: unknown) => log(`[settings row] Settings could not be asked to open ${page}: ${String(error)}`),
      );
    },
  };
});
