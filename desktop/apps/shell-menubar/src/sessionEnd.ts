// What happens from the menu's row to the computer going (T2200, T933; specs/34-session.md, section
// 5): the base is asked whether the end may happen, unfinished work is asked about, the compositor
// asks the windows to close, and the call is sent. One for the process, outside the tree, since the
// dialog, the bar's item and the cover all show it. What it stands on is given to it, so that a test
// can stand in for each.
//
// The locked screen starts one too (T2219), where the person was asked already and nothing of the session is
// shown: what would be a question here ends it there, and is said to the compositor in one word. Whatever ends it
// says one, so that nobody waits there for nothing.
import type { LeaveEnd, LeaveHolder, PreparedLeave, SessionWork, SleepResult } from "@rouge-kit/system";
import type { Ending, LeaveOrder, LeaveRefusal } from "@rouge-kit/shell-feed";

//
// Types.
//

export type SessionEnd = "restart" | "shutDown" | "signOut";

export type EndQuestion =
  | { readonly kind: "unfinished"; readonly end: SessionEnd; readonly work: SessionWork }
  | { readonly kind: "signedIn"; readonly end: SessionEnd; readonly people: readonly string[]; readonly more: number }
  | { readonly kind: "held"; readonly end: SessionEnd; readonly lines: readonly LeaveHolder[] }
  /** `hasClosed`: windows were asked to close before it came to nothing. */
  | { readonly kind: "failed"; readonly end: SessionEnd; readonly hasClosed: boolean }
  /** The service stopped waiting while work was still under way. */
  | { readonly kind: "gaveUp"; readonly end: SessionEnd; readonly app: string }
  | { readonly kind: "sleepRefused"; readonly apps: readonly string[] };

export interface SessionEndState {
  readonly question?: EndQuestion;
  /** What a chosen end waits for: an app by its id, undefined for a program that is no app. */
  readonly waiting?: { readonly end: SessionEnd; readonly app: string | undefined };
  readonly begun?: SessionEnd;
  /** The person took the tick out of "Open Them Again When You Sign In". */
  readonly isUnticked?: true;
}

export interface SessionEndSystem {
  readonly prepare: (end: SessionEnd) => Promise<PreparedLeave | LeaveEnd>;
  /** The work under way, and each change of it; `undefined` while it is not read yet. */
  readonly watchWork: (listener: (work: SessionWork | undefined) => void) => () => void;
  /** `number`: for that order of the locked screen's. */
  readonly order: (word: "begins" | "later" | "back", number?: number) => boolean;
  readonly watchEnding: (listener: (ending: Ending) => void) => () => void;
  readonly watchRefused: (listener: () => void) => () => void;
  readonly watchLocked: (listener: (isLocked: boolean) => void) => () => void;
  readonly watchLeave: (listener: (order: LeaveOrder, number: number) => void) => () => void;
  readonly sayLeaves: (why: LeaveRefusal, number: number) => void;
  readonly sleep: () => Promise<SleepResult>;
  /** Whether the person's setting has apps opened again, so that the question asks about this end. */
  readonly isReopeningOn: () => boolean;
  /** Says the box's answer for the end that is coming (T1806). */
  readonly sayReopens: (isReopening: boolean) => void;
  /** How long the cover stays after "begun", and how long an unanswered call is waited for. */
  readonly coverMs: Readonly<Record<SessionEnd, number>>;
}

export interface SessionEndStore {
  readonly state: () => SessionEndState;
  readonly subscribe: (listener: () => void) => () => void;
  readonly choose: (end: SessionEnd) => void;
  readonly sleep: () => void;
  readonly confirm: () => void;
  readonly cancel: () => void;
  readonly endAnyway: () => void;
  /** The box in the question was ticked or unticked. */
  readonly setReopening: (isReopening: boolean) => void;
}

//
// Constants.
//

/** After this long with windows left, the bar says what is waited for. */
const SAY_WAITING_MS = 1000;
/** A list of work that cannot be read holds nobody longer than this. */
const WORK_WAIT_MS = 3000;
/** At the locked screen nobody can answer an app: a window still there after this long has something to ask. */
const LOCKED_WAIT_MS = 5000;

//
// The store.
//

export function createSessionEnd(system: SessionEndSystem): SessionEndStore {
  let state: SessionEndState = {};
  const listeners = new Set<() => void>();
  /** The box, ticked each time an end is chosen. */
  let isUnticked = false;
  /** What the person confirmed it as. Undefined: they were not asked, and nothing is said. */
  let isReopening: boolean | undefined;
  const set = (next: SessionEndState) => {
    const { isUnticked: _, ...rest } = next;
    state = isUnticked && rest.question ? { ...rest, isUnticked: true } : rest;
    listeners.forEach((listener) => listener());
  };

  // One end at a time. `run` tells a late answer from the one that is waited for.
  let run = 0;
  let end: SessionEnd | undefined;
  let prepared: PreparedLeave | undefined;
  let isSent = false;
  let isOrdered = false;
  let stops: (() => void)[] = [];
  let timers: ReturnType<typeof setTimeout>[] = [];
  /** The work under way as last read. */
  let isWorkUnderWay = false;
  /** The end was started at the locked screen, by this order, which waits for a word of it. */
  let atLock: number | undefined;
  /** The same of a sleep. */
  let sleepAtLock: number | undefined;

  const stopWatching = () => {
    stops.forEach((stop) => stop());
    timers.forEach((timer) => clearTimeout(timer));
    stops = [];
    timers = [];
  };
  const later = (ms: number, then: () => void) => {
    const timer = setTimeout(then, ms);
    timers.push(timer);
    return timer;
  };

  /** Ends what is under way, short of a call that was sent, and leaves `next` on the screen. */
  const reset = (next: SessionEndState = {}) => {
    run++;
    stopWatching();
    if (isOrdered || state.waiting) system.order("back", atLock);
    prepared?.close();
    end = prepared = undefined;
    isSent = isOrdered = isWorkUnderWay = false;
    const { question } = next;
    if (atLock !== undefined) {
      system.sayLeaves(question?.kind === "unfinished" ? "work" : question?.kind === "signedIn" ? "people" : "failed", atLock);
      atLock = undefined;
      return set({});
    }
    set(next);
  };

  const failed = (what: SessionEnd, hasClosed: boolean) => reset({ question: { kind: "failed", end: what, hasClosed } });

  /** What an answer other than "ready" or "begun" puts on the screen. */
  const refusal = (what: SessionEnd, answer: LeaveEnd, hasClosed: boolean) => {
    if (answer.kind === "held") {
      reset({ question: { kind: "held", end: what, lines: answer.holders } });
    } else if (answer.kind === "administratorNeeded") {
      reset({ question: { kind: "signedIn", end: what, people: answer.people, more: answer.more } });
    } else {
      failed(what, hasClosed);
    }
  };

  const send = () => {
    const what = end;
    const to = prepared;
    if (!what || !to || isSent) return;
    isSent = true;
    stopWatching();
    set({});
    const mine = run;
    const hasClosed = isOrdered;
    void to
      .leave({
        onBegun: () => {
          if (mine !== run) return;
          set({ begun: what });
          later(system.coverMs[what], () => reset());
        },
      })
      .then((answer) => {
        if (mine !== run) return;
        if (answer.kind === "closedAfterBegun") return;
        if (answer.kind === "noAnswer") {
          // It went out, and nobody knows: it is never sent again by itself.
          later(system.coverMs[what], () => failed(what, hasClosed));
          return;
        }
        stopWatching();
        refusal(what, answer, hasClosed);
      });
  };

  const closeWindows = () => {
    if (!end || isOrdered || isSent) return;
    stopWatching();
    set({});
    const what = end;
    let isSeen = false;
    let first: string | undefined;
    let isSaying = false;
    let isSayingSoon = false;
    stops.push(
      system.watchEnding(({ left }) => {
        if (isSent) return;
        if (left === undefined) {
          // The compositor took the order back (the screen locked, for one).
          if (isSeen) reset();
          return;
        }
        isSeen = true;
        if (left.length === 0) return send();
        if (atLock !== undefined) {
          if (!isSayingSoon) {
            isSayingSoon = true;
            later(LOCKED_WAIT_MS, () => reset({ question: { kind: "unfinished", end: what, work: { apps: [], hasOthers: true } } }));
          }
          return;
        }
        first = left[0]?.id;
        if (isSaying) {
          set({ waiting: { end: what, app: first } });
        } else if (!isSayingSoon) {
          isSayingSoon = true;
          later(SAY_WAITING_MS, () => {
            isSaying = true;
            set({ waiting: { end: what, app: first } });
          });
        }
      }),
      system.watchRefused(() => {
        if (!isSent) {
          isOrdered = false;
          failed(what, false);
        }
      }),
    );
    // Said as late as this: the compositor keeps the word for 45 s until it hears of the end, and unfinished work
    // may be waited for far longer than that.
    if (isReopening !== undefined) system.sayReopens(isReopening);
    isOrdered = system.order("begins", atLock);
    // Where nothing takes the order, the end goes as it is.
    if (!isOrdered) send();
  };

  /** The service ended the connection before the call was sent. */
  const gone = () => {
    const what = end;
    if (!what || isSent) return;
    const app = state.waiting?.app;
    if (app !== undefined) {
      reset({ question: { kind: "gaveUp", end: what, app } });
    } else if (isOrdered) {
      failed(what, true);
    } else {
      reset();
    }
  };

  /** The work under way decides: ask, wait, or go on. */
  const followWork = () => {
    const what = end;
    if (!what) return;
    let isKnown = false;
    const see = (work: SessionWork | undefined) => {
      if (isSent || isOrdered || !work) return;
      isKnown = true;
      const isBusy = work.apps.length > 0 || work.hasOthers;
      isWorkUnderWay = isBusy;
      if (state.waiting) {
        if (isBusy) set({ waiting: { end: what, app: work.apps[0]?.app } });
        else closeWindows();
      } else if (isBusy) {
        const question = { kind: "unfinished", end: what, work } as const;
        if (atLock !== undefined) reset({ question });
        else set({ question });
      } else if (!state.question) {
        // (A question that is up stays: its Wait finds nothing left, with a press of its own.)
        closeWindows();
      }
    };
    later(WORK_WAIT_MS, () => {
      if (!isKnown) see({ apps: [], hasOthers: false });
    });
    stops.push(system.watchWork(see));
  };

  /** The box's answer, taken as the question that has it is confirmed. */
  const takeReopening = () => {
    if (state.question?.kind === "unfinished" && system.isReopeningOn()) isReopening = !isUnticked;
  };

  /** `isAgain`: the person tries the same end once more, and what they answered holds. */
  const choose = (what: SessionEnd, number?: number, isAgain = false) => {
    // An end that is under way is not begun again.
    if (end) {
      if (number !== undefined) system.sayLeaves("failed", number);
      return;
    }
    if (!isAgain) {
      isUnticked = false;
      isReopening = undefined;
    }
    set({});
    end = what;
    atLock = number;
    const mine = ++run;
    void system.prepare(what).then((answer) => {
      if (mine !== run) {
        if (answer.kind === "ready") answer.close();
        return;
      }
      if (answer.kind !== "ready") return refusal(what, answer, false);
      prepared = answer;
      void answer.ended.then(() => {
        if (mine === run) gone();
      });
      followWork();
    });
  };

  const sleep = () => {
    if (end) return;
    set({});
    void system.sleep().then((result) => {
      if (!end && result.kind === "refused") set({ question: { kind: "sleepRefused", apps: result.apps.map(({ app }) => app) } });
    });
  };

  const cancel = () => {
    if (!isSent) reset();
  };

  system.watchLocked((isLocked) => {
    if (isLocked && atLock === undefined && (end || state.question)) cancel();
  });
  system.watchLeave((order, number) => {
    if (order === "back") {
      // Nobody waits for a word any more. (A call that was sent goes on, and what becomes of it is asked about on
      // the desktop.)
      if (sleepAtLock === number) sleepAtLock = undefined;
      if (atLock !== number) return;
      atLock = undefined;
      if (!isSent) reset();
    } else if (order !== "sleep") {
      choose(order, number);
    } else {
      sleepAtLock = number;
      void system.sleep().then((result) => {
        if (sleepAtLock === number && result.kind !== "done") system.sayLeaves("failed", number);
      });
    }
  });

  return {
    state: () => state,
    subscribe: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    choose: (what) => choose(what),
    sleep,
    cancel,
    confirm: () => {
      const { question } = state;
      if (!question) return;
      takeReopening();
      if (question.kind === "unfinished") {
        // Wait. The press is taken now: there may be none when the work is done.
        if (!isWorkUnderWay) return closeWindows();
        system.order("later");
        set({ waiting: { end: question.end, app: question.work.apps[0]?.app } });
      } else if (question.kind === "signedIn") {
        reset();
      } else if (question.kind === "sleepRefused") {
        sleep();
      } else {
        choose(question.end, undefined, true);
      }
    },
    setReopening: (isOn) => {
      isUnticked = !isOn;
      set(state);
    },
    endAnyway: () => {
      takeReopening();
      if (isOrdered) send();
      else closeWindows();
    },
  };
}
