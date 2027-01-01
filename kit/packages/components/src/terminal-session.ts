// What a TerminalHandle does, apart from React: the native terminal it opens, the writes that wait,
// and the calls back to the program (docs/terminal.md).
//
// The terminal lasts as long as its hook (`hold`); a view only shows it (`attach`). The hook listens
// for what is the terminal's (input, title, bell), with a view or without; the view for what is its
// own (size, copy, links, refused input).
//
// Every pending write settles: as room comes, at `reset` and when the hook goes. A call that is out
// at a reset, and one of `onResize` when the view goes, is answered to nothing. And what the terminal
// said before the latest reset, or to a view that is gone, and is only now delivered, is heard by
// nobody.

/** Columns and rows, by name: what a session calls with them may take them in either order. */
export interface TerminalSize {
  readonly columns: number;
  readonly rows: number;
}

/** What became of a call to the program: `full` is tried again, `over` ends input. */
export type Took = "written" | "full" | "over";

export interface TerminalNews {
  readonly is: "taken" | "input" | "resize" | "title" | "copy" | "bell" | "link" | "confirmPaste" | "pasteDropped" | "selection" | "refused" | "left" | "measured";
  /** The number of the reset it was made after. */
  readonly reset: number;
  readonly ticket?: number;
  readonly bytes?: Uint8Array;
  readonly columns?: number;
  readonly rows?: number;
  readonly lines?: number;
  readonly text?: string;
  readonly isSelected?: boolean;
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
  /** The app's word on a paste it was asked about. */
  terminalPasteAnswered(id: number, ticket: number, isPasted: boolean): void;
  terminalClose(id: number): void;
}

/** What a menu of the app asks of the view. */
export type TerminalAction = "copy" | "paste" | "selectAll" | "clearHistory";

/** A paste that waits, because the program did not ask for marked pastes and would run it line by
 *  line. */
export interface TerminalPaste {
  /** How many lines it has: a line break at the very end starts no further one. */
  readonly lines: number;
  /** Aborts when the paste is dropped before the app has answered: the terminal is reset, its input
   *  is over, or the view goes. An answer after that does nothing. */
  readonly signal: AbortSignal;
}

/** Sends bytes to the program, as they are, and says what became of them. One call is out at a time. */
export type TerminalInputHandler = (bytes: Uint8Array) => Promise<Took>;

/** What the hook listens with, with a view or without. */
export interface TerminalListeners {
  readonly onInput: TerminalInputHandler;
  readonly onTitleChange: (title: string) => void;
  readonly onBell: () => void;
}

/** What the view listens with. */
export interface TerminalViewListeners {
  readonly onResize: (size: TerminalSize) => Promise<Took>;
  readonly onInputRefused: () => void;
  readonly onCopy: (text: string) => void;
  readonly onOpenLink: (url: string) => void;
  readonly onConfirmPaste: (paste: TerminalPaste) => Promise<boolean>;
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
  /** The columns and rows of the view, for attaching to a session with them: at its first layout,
   *  at once if there was one, the latest after a change. It waits while no view has been laid
   *  out. `undefined`: `signal` aborted or the hook is gone, so attach nothing, or go on with a
   *  size of your own if `signal` was a time limit. Never rejects. Sends nothing to the program. */
  readonly measured: (signal?: AbortSignal) => Promise<TerminalSize | undefined>;
  /** Whether something is selected now. */
  readonly hasSelection: () => boolean;
  /** Calls `listener` each time `hasSelection` answers otherwise. Returns what stops it. A
   *  component reads it with `useHasTerminalSelection`. */
  readonly onSelectionChange: (listener: () => void) => () => void;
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
  readonly attach: (listeners: () => TerminalViewListeners) => () => void;
  /** The hook is there. Returns what ends the terminal, unless the hook is back in the same turn,
   *  as when React runs its effects a second time. */
  readonly hold: () => () => void;
}

/** `own` gives the hook's listeners as they are now. */
export function makeTerminalSession(host: () => TerminalHost, source: string, own: () => TerminalListeners): TerminalSession {
  const pending = new Map<number, () => void>();
  let id: number | undefined;
  /** The hook is gone: nothing is opened any more. */
  let isEnded = false;
  /** The hook is mounted: only then is it called. */
  let isHeld = false;
  /** The hook's cleanup ran, and it has not come back. */
  let isEnding = false;
  /** The number of the latest reset: news of an earlier one is dropped. */
  let reset = 0;
  let listeners: (() => TerminalViewListeners) | undefined;
  /** Size calls up to this number were made to a view that is gone. */
  let gone = 0;
  /** Views that went and whose `left` has not come: what arrives meanwhile was said to them. */
  let leaving = 0;
  /** The view's size as last told, and who waits for the first one. */
  let measure: TerminalSize | undefined;
  const measuring = new Set<(size: TerminalSize | undefined) => void>();

  const tellMeasure = () => {
    for (const done of measuring) {
      done(measure);
    }
  };

  /** Whether something is selected, and who follows it. */
  let isSelected = false;
  const following = new Set<() => void>();
  const select = (to: boolean) => {
    if (isSelected !== to) {
      isSelected = to;
      for (const listener of [...following]) {
        listener();
      }
    }
  };

  /** The paste that the app is asked about and has not answered. */
  let asked: { readonly ticket: number; readonly aborter: AbortController } | undefined;

  /** The number of a paste that was said to be dropped before the question about it came: the two
   *  are told from two threads. No number is used twice, so the last one is enough. */
  let droppedUnasked: number | undefined;

  /** The paste that was asked about is gone: the app is told, and its answer is for nobody. */
  const dropAsked = () => {
    const was = asked;
    asked = undefined;
    was?.aborter.abort();
  };

  const settle = () => {
    for (const resolve of pending.values()) {
      resolve();
    }
    pending.clear();
  };

  const call = (from: number, ticket: number, made: (() => Promise<Took>) | undefined) => {
    const answer = (took: Took) => {
      if (id === from) {
        host().terminalAnswered(from, ticket, took);
      }
    };
    // Nobody is there: asked again, so that nothing is lost.
    if (!made) {
      answer("full");
      return;
    }
    // A call that throws is over, as one whose promise is rejected.
    try {
      made().then(answer, () => answer("over"));
    } catch {
      answer("over");
    }
  };

  /** Asks the view about a paste that waits. Without one, or with one that fails, it is a no. */
  const ask = (from: number, ticket: number, lines: number, view: TerminalViewListeners | undefined) => {
    const tell = (isPasted: boolean) => {
      if (id === from) {
        host().terminalPasteAnswered(from, ticket, isPasted);
      }
    };
    if (!view) {
      tell(false);
      return;
    }
    const mine = { ticket, aborter: new AbortController() };
    asked = mine;
    const answer = (isPasted: boolean) => {
      if (asked === mine) {
        asked = undefined;
        tell(isPasted);
      }
    };
    try {
      view.onConfirmPaste({ lines, signal: mine.aborter.signal }).then(
        isPasted => answer(isPasted === true),
        () => answer(false),
      );
    } catch {
      answer(false);
    }
  };

  const hear = (from: number, news: TerminalNews) => {
    if (from !== id) {
      return;
    }
    // The view's, whatever reset or view it was told around.
    if (news.is === "measured") {
      measure = { columns: news.columns!, rows: news.rows! };
      tellMeasure();
      return;
    }
    // Counted whatever reset it was told around.
    if (news.is === "left") {
      leaving--;
      return;
    }
    // By its number alone, whatever reset or view it was told around.
    if (news.is === "pasteDropped") {
      if (asked?.ticket === news.ticket) {
        dropAsked();
      } else {
        droppedUnasked = news.ticket;
      }
      return;
    }
    if (news.reset < reset) {
      return;
    }
    const { is, ticket = 0, bytes, columns = 0, rows = 0, lines = 0, text = "" } = news;
    const hook = isHeld ? own() : undefined;
    // What was said to a view that is gone is not the next one's.
    const view = leaving > 0 ? undefined : listeners?.();
    if (is === "taken") {
      pending.get(ticket)?.();
      pending.delete(ticket);
    } else if (is === "input") {
      call(from, ticket, hook && (() => hook.onInput(bytes!)));
    } else if (is === "resize") {
      if (ticket > gone && listeners) {
        const to = listeners();
        call(from, ticket, () => to.onResize({ columns, rows }));
      }
    } else if (is === "title") {
      hook?.onTitleChange(text);
    } else if (is === "selection") {
      select(news.isSelected === true);
    } else if (is === "bell") {
      hook?.onBell();
    } else if (is === "copy") {
      view?.onCopy(text);
    } else if (is === "link") {
      view?.onOpenLink(text);
    } else if (is === "confirmPaste") {
      if (ticket !== droppedUnasked) {
        ask(from, ticket, lines, view);
      }
    } else {
      view?.onInputRefused();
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

  /** A view is there, and the terminal for it. */
  const show = () => {
    const to = open();
    if (to !== undefined) {
      host().terminalShown(to, true);
    }
  };

  /** A menu's action is the view's to do. */
  const act = (action: TerminalAction) => () => {
    if (listeners && id !== undefined) {
      host().terminalAct(id, action);
    }
  };

  const handle: TerminalHandle = {
    measured: signal => {
      if (signal?.aborted || isEnded) {
        return Promise.resolve(undefined);
      }
      if (measure) {
        return Promise.resolve(measure);
      }
      return new Promise(resolve => {
        const done = (size: TerminalSize | undefined) => {
          measuring.delete(done);
          signal?.removeEventListener("abort", abort);
          resolve(size);
        };
        const abort = () => done(undefined);
        measuring.add(done);
        signal?.addEventListener("abort", abort);
      });
    },
    hasSelection: () => isSelected,
    onSelectionChange: listener => {
      following.add(listener);
      return () => {
        following.delete(listener);
      };
    },
    copy: act("copy"),
    paste: act("paste"),
    selectAll: act("selectAll"),
    clearHistory: act("clearHistory"),
    reset: () => {
      const to = open();
      if (to !== undefined) {
        reset = host().terminalReset(to);
        settle();
        dropAsked();
        droppedUnasked = undefined;
        select(false);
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

  const attach = (listen: () => TerminalViewListeners) => {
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
      dropAsked();
    };
  };

  const end = () => {
    isEnded = true;
    const was = id;
    id = undefined;
    settle();
    select(false);
    measure = undefined;
    tellMeasure();
    if (was !== undefined) {
      host().terminalClose(was);
    }
    dropAsked();
    droppedUnasked = undefined;
  };

  const hold = () => {
    isHeld = true;
    isEnding = false;
    // Back after its end, as a part that React hid and shows again: a new, empty terminal.
    if (isEnded) {
      isEnded = false;
      if (listeners) {
        show();
      }
    }
    return () => {
      isHeld = false;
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
