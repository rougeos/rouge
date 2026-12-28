// The app's own menu of its icon in the bar, while a person has it open (T2301).
import { current, watch, write, type WriteResult } from "./family.ts";
import { statusIcons, type StatusMenu } from "./sources.ts";

export interface OpenedStatusMenu {
  /** Tells the app that this row was chosen: once an opening, and only a row that was read last. */
  readonly press: (row: number) => Promise<WriteResult>;
  /** The app is told that its menu is closed, and `onRead` is told nothing more. */
  readonly close: () => void;
}

let openings = 0;

/** Opens the menu of an icon (`StatusIcon.id`), and closes the one that was open. The app is asked for it now, and
 *  `onRead` is told what it has, and each change, until `close`: an app that hangs is `silent` after a second or
 *  two. To be called only as a person opens it: the app learns of it. */
export function openStatusMenu(icon: number, onRead: (menu: Pick<StatusMenu, "state" | "rows">) => void): OpenedStatusMenu {
  const opening = (openings += 1);
  const NONE = { state: "none", rows: [] } as const;
  let [hasRead, isClosed] = [false, false];
  const stop = watch(statusIcons.menu, () => {
    const now = current(statusIcons.menu);
    if (now.kind === "value" && now.value?.opening === opening) {
      hasRead = true;
      onRead(now.value);
    } else if (now.kind !== "value" && hasRead) {
      // (The helper has ended, and knows nothing of this opening as it is back.)
      hasRead = false;
      onRead(NONE);
    }
  });
  void write(statusIcons.menu, { opening, open: icon }).then((result) => {
    if (result.kind !== "done" && !isClosed) {
      onRead(NONE);
    }
  });
  return {
    press: (row) => write(statusIcons.menu, { opening, press: row }),
    close: () => {
      isClosed = true;
      void write(statusIcons.menu, { opening, close: true });
      stop();
    },
  };
}
