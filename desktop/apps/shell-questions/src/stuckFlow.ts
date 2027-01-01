// The rules of the message on a window whose app does not answer (T2857). The click is the compositor's
// to see: it tells which app (`stuck` in the question's state), puts the message's card over that window,
// and takes the click away when the app answers again, when the window goes or behind the lock. It is put
// as the system's other questions are (startFailFlow.ts), on the same surface and with the same words to
// the compositor.
//
// - One message at a time; the compositor has the next one wait.
// - It waits while another question of the system's stands.
// - The app is shown only while the desktop, too, has it as not answering.
// - "Wait" and Escape close it; "Force Quit" ends that app the way the dock does, once the compositor
//   says that the press counts. Neither counts until the message has been in sight for half a second.
//   Where the compositor tells which copy of the app the window is of, that copy is ended and no other.
import { IN_SIGHT } from "@rouge-kit/components/in-sight";
import type { InputBegan } from "@rouge-kit/react/platform";
import type { AppState } from "@rouge-kit/shell-app-states/watch";
import type { QuestionFeed, QuestionLine, StuckPress } from "@rouge-kit/shell-feed";
import { nextPress } from "./pressNumber.ts";
import { pressRefusal } from "./pressRefusal.ts";

//
// Types.
//

export interface StuckView {
  /** What the compositor knows this message by. */
  readonly number: string;
  readonly app: AppState;
  /** The person's click is their last press: the message takes the keyboard. */
  readonly isAsked: boolean;
  /** Another with each message whose half second has to start: `drawn` is told this number. */
  readonly drawing: number;
}

export interface StuckFlow {
  readonly view: () => StuckView | undefined;
  readonly subscribe: (listener: () => void) => () => void;
  readonly drawn: (drawing: number) => void;
  readonly wait: (input: InputBegan | undefined) => void;
  readonly forceQuit: (input: InputBegan | undefined) => void;
}

export interface StuckSurroundings {
  readonly watchApps: (listener: (states: readonly AppState[]) => void) => void;
  readonly watchFeed: (listener: (feed: QuestionFeed | undefined) => void) => { readonly now: QuestionFeed | undefined };
  /** False: it was not written. */
  readonly say: (line: QuestionLine) => boolean;
  /** Whether another question of the system's stands, and each time that may have changed. */
  readonly isHeld: () => boolean;
  readonly watchHeld: (listener: () => void) => void;
  /** Force Quit: of the copy of that start, or with none the app as the dock ends it. False: it goes on. */
  readonly end: (app: AppState, start: string | undefined) => Promise<boolean>;
  readonly after: (ms: number, then: () => void) => () => void;
  /** `Date.now`. */
  readonly now: () => number;
  readonly log: (text: string) => void;
}

//
// Constants.
//

/** How long the compositor has to say whether a press counts, in ms. No word is no. */
export const JUDGE_WAIT = 1000;

//
// The flow.
//

export function stuckFlow(around: StuckSurroundings): StuckFlow {
  const { watchApps, watchFeed, say, isHeld, watchHeld, end, after, now, log } = around;
  const listeners = new Set<() => void>();
  let states: readonly AppState[] = [];
  let feed: QuestionFeed | undefined;
  /** The click that is shown or waits to be, and the app it is of. */
  let item: { readonly number: string; readonly of: number; readonly app: AppState; readonly start: string | undefined } | undefined;
  /** The last click that was answered: a state that was on its way still names it. */
  let over: number | undefined;
  let isUpSaid = false;
  let drawing = 0;
  let isDrawn = false;
  let isWaited = false;
  /** When the half second was over. */
  let armedAt = 0;
  let stopWaiting = () => {};
  /** The press on Force Quit that the compositor is asked about. */
  let sending: { readonly press: number; readonly stop: () => void } | undefined;
  let view: StuckView | undefined;

  const isSeen = () => item !== undefined && !isHeld() && feed?.mayShow === true && feed.up === item.number;

  const restartWait = () => {
    stopWaiting();
    drawing += 1;
    isDrawn = false;
    isWaited = false;
  };

  const publish = () => {
    view = isSeen() ? { number: item!.number, app: item!.app, isAsked: feed!.isAsked, drawing } : undefined;
    listeners.forEach((listener) => listener());
  };

  const sayUp = () => {
    if (!item) {
      return;
    }
    if (isHeld()) {
      // What the other says takes the place of this one; it is said again once that is over.
      if (isUpSaid) {
        say({ question: "down", number: item.number });
        isUpSaid = false;
      }
    } else if (feed && !isUpSaid) {
      // (Set first: what the compositor says back may come before `say` returns.)
      isUpSaid = true;
      isUpSaid = say({ question: "stuck", number: item.number, of: item.of });
    }
  };

  const clear = () => {
    sending?.stop();
    sending = undefined;
    isUpSaid = false;
    item = undefined;
    restartWait();
  };

  const appOf = ({ appId, program }: StuckPress) =>
    states.find((state) => state.condition === "notAnswering" && (appId !== undefined ? state.appId === appId : state.program === program));

  /** The message follows the click that the compositor tells, and how its app is. */
  const next = () => {
    const stuck = feed?.stuck;
    const app = stuck && stuck.number !== over ? appOf(stuck) : undefined;
    if (item && (app === undefined || item.of !== stuck!.number)) {
      if (isUpSaid) {
        say({ question: "down", number: item.number });
      }
      clear();
    }
    if (app) {
      if (!item) {
        item = { number: `stuck-${stuck!.number}`, of: stuck!.number, app, start: stuck!.start };
        restartWait();
      } else {
        item = { ...item, app, start: stuck!.start };
      }
      sayUp();
    }
  };

  const answer = (isForced: boolean) => {
    const { number, of, app, start } = item!;
    over = of;
    say({ question: "closed", number });
    clear();
    if (isForced) {
      void end(app, start).then((isOver) => {
        if (!isOver) {
          log("[stuck] an app goes on after it was ended");
        }
      });
    }
    publish();
  };

  /** The compositor's word on the press that is under way. */
  const judged = (of: object, isCounted: boolean, why = "the compositor says that it does not count") => {
    if (sending !== of) {
      return;
    }
    sending!.stop();
    sending = undefined;
    if (isCounted) {
      return answer(true);
    }
    log(`[stuck] a press did not count: ${why}`);
    restartWait();
    publish();
  };

  const isArmed = (input: InputBegan | undefined) => {
    const why = pressRefusal({ isSeen: isSeen(), isDrawn, isWaited, isSending: sending !== undefined }, input, armedAt);
    if (why) {
      log(`[stuck] a press was not taken: ${why}`);
    }
    return why === undefined;
  };

  feed = watchFeed((told) => {
    const was = isSeen();
    const wasHidden = feed?.hidden;
    if (!told) {
      isUpSaid = false;
    }
    feed = told;
    next();
    if (was !== isSeen() || (told !== undefined && wasHidden !== undefined && told.hidden !== wasHidden)) {
      restartWait();
    }
    if (sending && told?.judged?.press === sending.press) {
      judged(sending, told.judged.counts);
    }
    publish();
  }).now;
  watchHeld(() => {
    const was = view !== undefined;
    sayUp();
    if (was !== isSeen()) {
      restartWait();
      publish();
    }
  });
  watchApps((told) => {
    states = told;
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
    wait: (input) => {
      if (isArmed(input)) {
        answer(false);
      }
    },
    forceQuit: (input) => {
      if (!isArmed(input)) {
        return;
      }
      const press = nextPress();
      let stopJudging = () => {};
      const mine = { press, stop: () => stopJudging() };
      sending = mine;
      stopJudging = after(JUDGE_WAIT, () => judged(mine, false, "no word of the compositor on it in time"));
      publish();
      if (!say({ question: "answered", number: item!.number, press })) {
        judged(mine, false, "the compositor could not be asked");
      }
    },
  };
}
