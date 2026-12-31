// The desktops of the bar's screen, from the compositor's feed (T629; @rouge-kit/shell-feed): the
// dots' controller (kit/docs/app-structure.md).
import { controller } from "@rouge-kit/react";
import { useEffect, useState } from "react";
import { askForDesktop, watchDesktops, type DesktopRow } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface DesktopsController {
  /** From left to right, each by its number, and the one shown; undefined where the bar cannot know. */
  readonly row: DesktopRow | undefined;
  /** Shows that one. */
  readonly go: (desktop: number) => void;
}

//
// Controller.
//

export const useDesktops = controller(function useDesktops(): DesktopsController {
  const [row, setRow] = useState<DesktopRow | undefined>(undefined);

  useEffect(() => {
    const watch = watchDesktops(setRow);
    setRow(watch.now);
    return watch.stop;
  }, []);

  return { row, go: askForDesktop };
});
