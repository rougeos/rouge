// The name to show for an app's id: the app name's controller (kit/docs/app-structure.md).
//
// Read from what the app installed (`apps.names`, kit/system/README.md): our apps' declarations and
// other apps' desktop entries. An id with no name there is shown whole, as the window gave it: its
// last part alone would let any client's `x.y.Files` read as our Files.
//
// In the bar's first second an id with no name yet shows nothing, so that it does not flash before
// its name: the image's names come first, the other apps' a moment later. Then the id, which is what
// is left if none comes.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { apps, useSystemValue } from "@rouge-kit/system";

//
// Types.
//

export interface AppNameController {
  /** Undefined with no app, and in the bar's first second while there is no name for it. */
  readonly name: string | undefined;
}

//
// Constants.
//

const PATIENCE_MS = 1000;

//
// Controller.
//

export const useAppName = controller(function useAppName(appId: string | undefined): AppNameController {
  const installed = useSystemValue(apps.names);
  const [hasWaited, setHasWaited] = useState(false);

  useEffect(() => {
    const timer = setTimeout(() => setHasWaited(true), PATIENCE_MS);
    return () => clearTimeout(timer);
  }, []);

  const known = installed.kind === "value" && appId !== undefined ? installed.value.names.get(appId) : undefined;
  return { name: known ?? (hasWaited ? appId : undefined) };
});
