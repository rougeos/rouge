// Whether the computer has Settings, for a menu's row that opens one of its pages. Only the system's
// own counts: an app that a person installed under its id is never taken for it.
import { controller } from "@rouge-kit/react";
import { apps, useSystemValue } from "@rouge-kit/system";

//
// Controller.
//

export const useHasSettings = controller(function useHasSettings(): boolean {
  const installed = useSystemValue(apps.names);
  return installed.kind === "value" && installed.value.apps.get("com.rougeos.Settings")?.isSystem === true;
});
