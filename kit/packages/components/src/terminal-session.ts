// What a TerminalHandle does, apart from React: the native terminal it opens, the writes that wait,
// and the calls back to the program (docs/terminal.md).
//
// The terminal lasts as long as its hook (`hold`); a view only shows it (`attach`).
//
// Every pending write settles: as room comes, at `reset` and when the hook goes. A call of `onInput`
// or `onResize` that is out at a reset or when the view goes is answered to nothing. And what the
// terminal said before the latest reset or to a view that is gone, and is only now delivered, is
// heard by nobody.

/** Columns and rows, by name: what a session calls with them may take them in either order. */
export interface TerminalSize {
  readonly columns: number;
  readonly rows: number;
}

/** What became of a call to the program: `full` is tried again, `over` ends input. */
export type Took = "written" | "full" | "over";

export interface TerminalNews {
  readonly is: "taken" | "input" | "resize" | "title" | "copy" | "bell" | "link" | "refused" | "left";
  /** The number of the reset it was made after. */
  readonly reset: number;
  readonly ticket?: number;
  readonly bytes?: Uint8Array;
  readonly columns?: number;
  readonly rows?: number;
  readonly text?: string;
}

/** The native module's calls. */
export interface TerminalHost {
  terminalOpen(source: string, onNews: (news: TerminalNews) => void): number;
  /** Whether a view shows it (none does when opened). Gives the number of the latest call: when the
   *  view goes, calls up to it are its own, and `left` is told after all that was said to it. */
  terminalShown(id: number, isShown: boolean): number;
  /** A number to be told back (`taken`) when more can be written; nothing when it can be at once. */
  terminalWrite(id: number, bytes: Uint8Array): number | null | undefined;
  /** Gives the number of this reset. */
  terminalReset(id: number): number;
  terminalGoLive(id: number): void;
  terminalSetSize(id: number, columns: number, rows: number): void;
  terminalAnswered(id: number, ticket: number, took: Took): void;
  terminalAct(id: number, action: TerminalAction): void;
  terminalClose(id: number): void;
}

/** What a menu of the app asks of the view. */
export type TerminalAction = "copy" | "paste" | "selectAll" | "clearHistory";

/** What the view listens with. */
export interface TerminalListeners {
  readonly onInput: (bytes: Uint8Array) => Promise<Took>;
  readonly onResize: (size: TerminalSize) => Promise<Took>;
  readonly onInputRefused: () => void;
  readonly onTitleChange: (title: string) => void;
  readonly onBell: () => void;
  readonly onCopy: (text: string) => void;
  readonly onOpenLink: (url: string) => void;
}

export interface TerminalHandle {
  /** Forget everything; a replay begins. */
  readonly reset: () => void;
  /** The history ended. */
  readonly goLive: () => void;
  /** Resolves when more can be taken. Never rejects. */
  readonly write: (bytes: Uint8Array) => Promise<void>;
  /** A size the session says. */
  readonly setSize: (size: TerminalSize) => void;
  /** The selection to the clipboard. */
  readonly copy: () => void;
  /** The clipboard to the program, as its keys would. */
  readonly paste: () => void;
  readonly selectAll: () => void;
  /** Lets the older lines go; the screen stays. */
  readonly clearHistory: () => void;
}

export interface TerminalSession {
  readonly source: string;
  readonly handle: TerminalHandle;
  /** The view is there, with what it listens with. Returns what takes it away again. */
  readonly attach: (listeners: () => TerminalListeners) => () => void;
  /** The hook is there. Returns what ends the terminal, unless the hook is back in the same turn,
   *  as when React runs its effects a second time. */
  readonly hold: () => () => void;
}

export function makeTerminalSession(host: () => TerminalHost, source: string): TerminalSession {
  const pending = new Map<number, () => void>();
  let id: number | undefined;
  /** The hook is gone: nothing is opened any more. */
  let isEnded = false;
  /** The hook's cleanup ran, and it has not come back. */
  let isEnding = false;
  /** The number of the latest reset: news of an earlier one is dropped. */
  let reset = 0;
  let listeners: (() => TerminalListeners) | undefined;
  /** Calls up to this number were made to a view that is gone. */
  let gone = 0;
  /** Views that went and whose `left` has not come: what arrives meanwhile was said to them. */
  let leaving = 0;
  /** A title that no view has heard. */
  let title: string | undefined;

  const settle = () => {
    for (const resolve of pending.values()) {
      resolve();
    }
    pending.clear();
  };

  const call = (from: number, ticket: number, made: (to: TerminalListeners) => Promise<Took>) => {
    const answer = (took: Took) => {
      if (id === from && ticket > gone) {
        host().terminalAnswered(from, ticket, took);
      }
    };
    // Of a view that is gone.
    if (!listeners || ticket <= gone) {
      return;
    }
    // A call that throws is over, as one whose promise is rejected.
    try {
      made(listeners()).then(answer, () => answer("over"));
    } catch {
      answer("over");
    }
  };

  const hear = (from: number, news: TerminalNews) => {
    if (from !== id) {
      return;
    }
    // Counted whatever reset it was told around.
    if (news.is === "left") {
      leaving--;
      return;
    }
    if (news.reset < reset) {
      return;
    }
    const { is, ticket = 0, bytes, columns = 0, rows = 0, text = "" } = news;
    if (is === "taken") {
      pending.get(ticket)?.();
      pending.delete(ticket);
    } else if (is === "input") {
      call(from, ticket, to => to.onInput(bytes!));
    } else if (is === "resize") {
      call(from, ticket, to => to.onResize({ columns, rows }));
    } else if (is === "title") {
      if (listeners) {
        listeners().onTitleChange(text);
      } else {
        title = text;
      }
    } else if (leaving > 0 || !listeners) {
      return;
    } else if (is === "copy") {
      listeners().onCopy(text);
    } else if (is === "bell") {
      listeners().onBell();
    } else if (is === "link") {
      listeners().onOpenLink(text);
    } else {
      listeners().onInputRefused();
    }
  };

  /** The native terminal, opened at the first need of it; none once the hook is gone. */
  const open = (): number | undefined => {
    if (id === undefined && !isEnded) {
      reset = 0;
      gone = 0;
      leaving = 0;
      const opened: number = host().terminalOpen(source, news => hear(opened, news));
      id = opened;
    }
    return id;
  };

  /** A view is there, and the terminal for it: what waited for one goes to it. */
  const show = () => {
    const to = open();
    if (to === undefined) {
      return;
    }
    host().terminalShown(to, true);
    if (title !== undefined) {
      listeners!().onTitleChange(title);
      title = undefined;
    }
  };

  /** A menu's action is the view's to do. */
  const act = (action: TerminalAction) => () => {
    if (listeners && id !== undefined) {
      host().terminalAct(id, action);
    }
  };

  const handle: TerminalHandle = {
    copy: act("copy"),
    paste: act("paste"),
    selectAll: act("selectAll"),
    clearHistory: act("clearHistory"),
    reset: () => {
      const to = open();
      if (to !== undefined) {
        reset = host().terminalReset(to);
        title = undefined;
        settle();
      }
    },
    goLive: () => {
      const to = open();
      if (to !== undefined) {
        host().terminalGoLive(to);
      }
    },
    write: bytes => {
      const to = open();
      const ticket = to === undefined ? undefined : host().terminalWrite(to, bytes);
      return ticket === undefined || ticket === null ? Promise.resolve() : new Promise(resolve => pending.set(ticket, resolve));
    },
    setSize: ({ columns, rows }) => {
      const to = open();
      if (to !== undefined) {
        host().terminalSetSize(to, columns, rows);
      }
    },
  };

  const attach = (listen: () => TerminalListeners) => {
    listeners = listen;
    show();
    return () => {
      // Another view listens since.
      if (listeners !== listen) {
        return;
      }
      listeners = undefined;
      if (id !== undefined) {
        leaving++;
        gone = host().terminalShown(id, false);
      }
    };
  };

  const end = () => {
    isEnded = true;
    title = undefined;
    const was = id;
    id = undefined;
    settle();
    if (was !== undefined) {
      host().terminalClose(was);
    }
  };

  const hold = () => {
    isEnding = false;
    // Back after its end, as a part that React hid and shows again: a new, empty terminal.
    if (isEnded) {
      isEnded = false;
      if (listeners) {
        show();
      }
    }
    return () => {
      isEnding = true;
      queueMicrotask(() => {
        if (isEnding) {
          isEnding = false;
          end();
        }
      });
    };
  };

  return { source, handle, attach, hold };
}
