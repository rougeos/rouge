// The app's own menu of its icon in the bar, while a person has it open (T2301).
import { current, watch, write, type WriteResult } from "./family.ts";
import { statusIcons, type StatusMenu } from "./sources.ts";

export interface OpenedStatusMenu {
  /** Tells the app that this row was chosen: once an opening, and only a row that was read last. `token` lets it bring
   *  a window forward for that (`launchEnvironment`); one that takes long, or fails, is gone without. */
  readonly press: (row: number, token: Promise<string | undefined>) => Promise<WriteResult>;
  /** The app is told that its menu is closed, and `onRead` is told nothing more. */
  readonly close: () => void;
}

type Told = Parameters<typeof statusIcons.menu.write>[0];

/** A token is there within a few milliseconds, or something is wrong. */
const TOKEN_MS = 250;

let openings = 0;
/** A press that waits for its token, and what is written after it: the press has to be told before the close. */
let last: Promise<void> | undefined;

function send(value: Told | Promise<Told>): Promise<WriteResult> {
  if (last === undefined && !(value instanceof Promise)) {
    return write(statusIcons.menu, value);
  }
  return new Promise((resolve) => {
    const mine = Promise.all([value, last]).then(([value]) => {
      resolve(write(statusIcons.menu, value));
      if (last === mine) {
        last = undefined;
      }
    });
    last = mine;
  });
}

/** The token, or none once it is late. */
function soon(token: Promise<string | undefined>): Promise<string | undefined> {
  return new Promise((resolve) => {
    const late = setTimeout(resolve, TOKEN_MS, undefined);
    token.catch(() => undefined).then((token) => {
      clearTimeout(late);
      resolve(token);
    });
  });
}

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
    } else if (hasRead) {
      // (Another was opened, or the helper has ended: it knows nothing of this opening as it is back.)
      hasRead = false;
      onRead(NONE);
    }
  });
  void send({ opening, open: icon }).then((result) => {
    if (result.kind !== "done" && !isClosed) {
      onRead(NONE);
    }
  });
  return {
    press: (row, token) => send(soon(token).then((token) => ({ opening, press: row, token }))),
    close: () => {
      isClosed = true;
      void send({ opening, close: true });
      stop();
    },
  };
}
