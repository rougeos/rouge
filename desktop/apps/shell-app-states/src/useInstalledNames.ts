// The installed apps' names and icons for the parts of the desktop that say of an open app who it is: one
// that is removed stays in it while it has a window (installedNames.ts, T2850).
import { useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import type { AppNames, SystemValue } from "@rouge-kit/system";
import { currentInstalledNames, watchInstalledNames } from "./installedNames.ts";

//
// Controller.
//

export const useInstalledNames = controller(function useInstalledNames(): SystemValue<AppNames> {
  return useSyncExternalStore(watchInstalledNames, currentInstalledNames);
});
