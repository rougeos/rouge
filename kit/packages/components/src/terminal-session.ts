// What a TerminalHandle does, apart from React: the native terminal it opens, the writes that wait,
// and the calls back to the program (docs/terminal.md).
//
// Every pending write settles: at `reset` and when the view goes away they resolve at once. A call of
// `onInput` or `onResize` that is out then is answered to nothing: its number is no more. And what the
// terminal said before the latest reset, and is only now delivered, is heard by nobody.

/** Columns and rows, by name: what a session calls with them may take them in either order. */
export interface TerminalSize {
  readonly columns: number;
  readonly rows: number;
}

/** What became of a call to the program: `full` is tried again, `over` ends input. */
export type Took = "written" | "full" | "over";

export interface TerminalNews {
  readonly is: "taken" | "input" | "resize" | "title" | "copy" | "bell" | "link" | "refused";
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
}

export function makeTerminalSession(host: () => TerminalHost, source: string): TerminalSession {
  const pending = new Map<number, () => void>();
  let id: number | undefined;
  let isGone = false;
  /** The number of the latest reset: news of an earlier one is dropped. */
  let reset = 0;
  let listeners: (() => TerminalListeners) | undefined;

  const settle = () => {
    for (const resolve of pending.values()) {
      resolve();
    }
    pending.clear();
  };

  const call = (from: number, ticket: number, made: (to: TerminalListeners) => Promise<Took>) => {
    const answer = (took: Took) => {
      if (id === from) {
        host().terminalAnswered(from, ticket, took);
      }
    };
    if (!listeners) {
      answer("full");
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
    if (from !== id || news.reset < reset) {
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
      listeners?.().onTitleChange(text);
    } else if (is === "copy") {
      listeners?.().onCopy(text);
    } else if (is === "bell") {
      listeners?.().onBell();
    } else if (is === "link") {
      listeners?.().onOpenLink(text);
    } else {
      listeners?.().onInputRefused();
    }
  };

  /** The native terminal, opened at the first need of it; none once the view is gone. */
  const open = (): number | undefined => {
    if (id === undefined && !isGone) {
      reset = 0;
      const opened: number = host().terminalOpen(source, news => hear(opened, news));
      id = opened;
    }
    return id;
  };

  const act = (action: TerminalAction) => () => {
    const to = open();
    if (to !== undefined) {
      host().terminalAct(to, action);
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
    isGone = false;
    listeners = listen;
    open();
    return () => {
      isGone = true;
      listeners = undefined;
      const was = id;
      id = undefined;
      settle();
      if (was !== undefined) {
        host().terminalClose(was);
      }
    };
  };

  return { source, handle, attach };
}
