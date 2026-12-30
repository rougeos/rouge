// The rules of the dialog of an app that closed before it showed a window (T2794). Which ends those are
// is worked out where windows, launches and ends are joined (shell-app-states, joinAppStates.ts); here is
// the asking. It is put as the system's other questions are (linkFlow.ts), on the same surface and with
// the same words to the compositor, so it takes no keyboard by itself, is not drawn behind the lock, the
// key to what waits goes to it, and a press counts only once the compositor says that it began half a
// second or more after the dialog was in sight.
//
// - One dialog at a time, the oldest first, and one for an app: a newer failure of the same app takes the
//   place of the one that stands, with its half second again.
// - It waits while another question of the system's stands.
// - "Try Again" opens the app; "OK" and Escape close. Either answers it, and the app's mark goes.
// - One that is no longer listed goes: the app was opened again, or its mark was taken away.
import { countsFrom, IN_SIGHT } from "@rouge-kit/components/in-sight";
import type { InputBegan } from "@rouge-kit/react/platform";
import type { QuestionFeed, QuestionLine, WaitingPlace } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface Failed {
  readonly appId: string;
  readonly start: string;
}

export interface StartFailView {
  /** What the compositor knows this dialog by. */
  readonly number: string;
  readonly app: string;
  /** How often the key that goes to what waits has led to it: the card takes the focus each time. */
  readonly reached: number;
  /** Another with each dialog whose half second has to start: `drawn` is told this number. */
  readonly drawing: number;
}

export interface StartFailFlow {
  readonly view: () => StartFailView | undefined;
  readonly subscribe: (listener: () => void) => () => void;
  readonly drawn: (drawing: number) => void;
  readonly tryAgain: (input: InputBegan | undefined) => void;
  readonly close: (input: InputBegan | undefined) => void;
}

export interface StartFailSurroundings {
  /** The apps that are still to be said, at each change; those that are installed alone. */
  readonly watchFailed: (listener: (failed: readonly Failed[]) => void) => void;
  readonly watchFeed: (listener: (feed: QuestionFeed | undefined) => void) => { readonly now: QuestionFeed | undefined };
  readonly watchKey: (listener: (place: WaitingPlace) => void) => void;
  /** False: it was not written. */
  readonly say: (line: QuestionLine) => boolean;
  /** Whether another question of the system's stands, and each time that may have changed. */
  readonly isHeld: () => boolean;
  readonly watchHeld: (listener: () => void) => void;
  /** Takes the app's mark away. */
  readonly dismiss: (app: string) => void;
  readonly start: (app: string) => void;
  readonly after: (ms: number, then: () => void) => () => void;
  /** `Date.now`. */
  readonly now: () => number;
}

//
// Constants.
//

/** How long the compositor has to say whether a press counts, in ms. No word is no. */
export const JUDGE_WAIT = 1000;

//
// The flow.
//

export function startFailFlow(around: StartFailSurroundings): StartFailFlow {
  const { watchFailed, watchFeed, watchKey, say, isHeld, watchHeld, dismiss, start, after, now } = around;
  const listeners = new Set<() => void>();
  let failed: readonly Failed[] = [];
  /** The starts that were answered: a list that was on its way still names them. */
  const over = new Set<string>();
  let item: { readonly number: string; readonly app: string; readonly start: string } | undefined;
  let numbers = 0;
  let feed: QuestionFeed | undefined;
  let isUpSaid = false;
  let drawing = 0;
  let isDrawn = false;
  let isWaited = false;
  /** When the half second was over. */
  let armedAt = 0;
  let stopWaiting = () => {};
  let presses = 0;
  /** The press that the compositor is asked about. */
  let sending: { readonly isAgain: boolean; readonly press: number; readonly stop: () => void } | undefined;
  let reached = 0;
  let view: StartFailView | undefined;

  const isSeen = () => item !== undefined && !isHeld() && feed?.mayShow === true && feed.up === item.number;

  const restartWait = () => {
    stopWaiting();
    drawing += 1;
    isDrawn = false;
    isWaited = false;
  };

  const publish = () => {
    reached = isSeen() ? reached : 0;
    view = isSeen() ? { number: item!.number, app: item!.app, reached, drawing } : undefined;
    listeners.forEach((listener) => listener());
  };

  const sayUp = () => {
    if (isHeld()) {
      // What the other says takes the place of this one; it is said again once that is over.
      if (isUpSaid) {
        say({ question: "down", number: item!.number });
        isUpSaid = false;
      }
    } else if (item && feed && !isUpSaid) {
      // (Set first: what the compositor says back may come before `say` returns.)
      isUpSaid = true;
      isUpSaid = say({ question: "up", number: item.number, app: item.app, token: undefined });
    }
  };

  const clear = () => {
    sending?.stop();
    sending = undefined;
    if (item && isUpSaid) {
      say({ question: "down", number: item.number });
    }
    isUpSaid = false;
    item = undefined;
    reached = 0;
    restartWait();
  };

  /** The one that stands stays while it is listed; a newer start of its app takes its place. */
  const next = () => {
    const open = failed.filter((one) => !over.has(one.start));
    const same = item && open.find((one) => one.appId === item!.app);
    if (item && same?.start !== item.start) {
      clear();
    }
    const first = same ?? open[0];
    if (!item && first) {
      numbers += 1;
      item = { number: `failed-${numbers}`, app: first.appId, start: first.start };
      restartWait();
    }
    if (item) {
      sayUp();
    }
  };

  const answer = (isAgain: boolean) => {
    const { app, start: answered } = item!;
    over.add(answered);
    clear();
    dismiss(app);
    if (isAgain) {
      start(app);
    }
    next();
    publish();
  };

  /** The compositor's word on the press that is under way. */
  const judged = (of: object, isCounted: boolean) => {
    if (sending !== of) {
      return;
    }
    const { isAgain, stop } = sending!;
    stop();
    sending = undefined;
    if (isCounted) {
      return answer(isAgain);
    }
    restartWait();
    publish();
  };

  const send = (input: InputBegan | undefined, isAgain: boolean) => {
    if (!(isSeen() && isDrawn && isWaited && !sending && countsFrom(input, armedAt))) {
      return;
    }
    const press = ++presses;
    let stopJudging = () => {};
    const mine = { isAgain, press, stop: () => stopJudging() };
    sending = mine;
    stopJudging = after(JUDGE_WAIT, () => judged(mine, false));
    publish();
    if (!say({ question: "answered", number: item!.number, press })) {
      judged(mine, false);
    }
  };

  feed = watchFeed((told) => {
    const was = isSeen();
    const wasHidden = feed?.hidden;
    if (!told) {
      isUpSaid = false;
    }
    feed = told;
    if (was !== isSeen() || (told !== undefined && wasHidden !== undefined && told.hidden !== wasHidden)) {
      restartWait();
    }
    if (item) {
      sayUp();
    }
    if (sending && told?.judged?.press === sending.press) {
      judged(sending, told.judged.counts);
    }
    publish();
  }).now;
  watchKey((place) => {
    if (place === "question" && isSeen()) {
      reached += 1;
      publish();
    }
  });
  watchHeld(() => {
    const was = view !== undefined;
    if (item) {
      sayUp();
    }
    if (was !== isSeen()) {
      restartWait();
      publish();
    }
  });
  watchFailed((told) => {
    failed = told;
    for (const answered of over) {
      if (!told.some((one) => one.start === answered)) {
        over.delete(answered);
      }
    }
    next();
    publish();
  });

  return {
    view: () => view,
    subscribe: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    drawn: (of) => {
      if (of !== drawing || isDrawn || !isSeen()) {
        return;
      }
      isDrawn = true;
      stopWaiting = after(IN_SIGHT, () => {
        isWaited = true;
        armedAt = now();
      });
    },
    tryAgain: (input) => send(input, true),
    close: (input) => send(input, false),
  };
}
