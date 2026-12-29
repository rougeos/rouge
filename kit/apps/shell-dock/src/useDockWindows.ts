// The person's windows, as the compositor tells the dock alone of them (T2390): its controller of the
// windows (kit/docs/app-structure.md). A title is private: it is shown in a menu, and never logged.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { bringWindow, moveWindow, watchWindows, type ToldWindow } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface DockWindowsController {
  /** On every desktop, the one used last first. None where the compositor tells of none. */
  readonly windows: readonly ToldWindow[];
  /** One comes forward with the keyboard, and its desktop with it: for the person's press on the dock,
   *  each good for one. */
  readonly onBring: (window: number) => void;
  /** One comes forward too, and the pointer and the arrow keys move it until the person puts it down. */
  readonly onMove: (window: number) => void;
}

//
// Constants.
//

const NONE: readonly ToldWindow[] = [];

//
// Controller.
//

export const useDockWindows = controller(function useDockWindows(): DockWindowsController {
  const [windows, setWindows] = useState(NONE);

  useEffect(() => {
    const watch = watchWindows((told) => setWindows(told ?? NONE));
    setWindows(watch.now ?? NONE);
    return watch.stop;
  }, []);

  return { windows, onBring: bringWindow, onMove: moveWindow };
});
