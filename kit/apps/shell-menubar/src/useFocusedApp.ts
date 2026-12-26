// The app whose window has the focus, from the compositor's feed to the shell's pieces (T431;
// @rouge-kit/shell-feed): the menu bar's controller (kit/docs/app-structure.md).
import { controller } from "@rouge-kit/react";
import { useEffect, useState } from "react";
import { watchFocus, type FocusedApp } from "@rouge-kit/shell-feed";

export type { FocusedApp } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface FocusedAppController {
  /** The app whose window has the focus; undefined when none has, or when the bar cannot know. */
  readonly app: FocusedApp | undefined;
}

//
// Controller.
//

export const useFocusedApp = controller(function useFocusedApp(): FocusedAppController {
  const [app, setApp] = useState<FocusedApp | undefined>(undefined);

  useEffect(() => {
    const watch = watchFocus(setApp);
    setApp(watch.now);
    return watch.stop;
  }, []);

  return { app };
});
