// The rules of the question whether a web page's link may open an app (desktop/portal/docs/app-links.md).
// It is put to the person as the system's other questions are (questionFlow.ts), on the same surface and
// with the same words to the compositor: it takes the keyboard by itself only where the person's press
// asked for it, it is not drawn behind the lock, the key to what waits goes to it, and a press counts only
// once the compositor says that it began half a second or more after the dialog was in sight.
//
// - What the portal says is asked is the one way in. One dialog at a time. A question that the portal
//   takes back takes its dialog with it, and one that is not on the screen yet is never drawn.
// - It waits while the system's question or a disk's dialog stands: the compositor knows one at a time.
// - A yes and a no are both a press that the compositor counts. A yes carries the activation token of
//   that press, so that the app comes forward.
// - A question is raised only once the screen is known to be open. A lock ends it: it is closed, and it
//   is not drawn again. A no and a closing are said again until the portal has taken them.
// - Without the compositor's feed the screen is told as locked, and an answer under way is dropped.
// - The portal is told how the screen is at each change and when it asks: one call at a time, in order,
//   a lock before anything else, and again until the portal has taken it.
// - The activation token is waited for only so long: the yes goes without it, and the portal then has
//   the token of the press in the browser.
import { IN_SIGHT } from "@rouge-kit/components/in-sight";
import type { InputBegan } from "@rouge-kit/react/platform";
import type { QuestionFeed, QuestionLine } from "@rouge-kit/shell-feed";
import type { WebLinkAsked, WebLinkQuestions, WebLinkTold } from "@rouge-kit/system/web-link-questions";
import { nextPress } from "./pressNumber.ts";
import { pressRefusal } from "./pressRefusal.ts";

//
// Types.
//

export interface WebLinkView {
  readonly asked: WebLinkAsked;
  /** The person's press in the browser asked for it: it takes the keyboard by itself. */
  readonly isAsked: boolean;
  /** It came with no keyboard, so a screen reader is told that a question waits. */
  readonly isSaid: boolean;
  /** Another with each dialog whose half second has to start: `drawn` is told this number. */
  readonly drawing: number;
}

export interface WebLinkFlow {
  readonly view: () => WebLinkView | undefined;
  readonly subscribe: (listener: () => void) => () => void;
  /** A question is here, seen or not: another question of the system's waits (useLinkQuestion.ts). */
  readonly stands: () => boolean;
  readonly drawn: (drawing: number) => void;
  /** The yes for the app at this place. */
  readonly open: (index: number, input: InputBegan | undefined) => void;
  readonly cancel: (input: InputBegan | undefined) => void;
}

export interface WebLinkSurroundings {
  readonly service: WebLinkQuestions;
  readonly watchFeed: (listener: (feed: QuestionFeed | undefined) => void) => { readonly now: QuestionFeed | undefined };
  /** False: it was not written. */
  readonly say: (line: QuestionLine) => boolean;
  /** Whether another question of the system's stands, and each time that may have changed. */
  readonly isHeld: () => boolean;
  readonly watchHeld: (listener: () => void) => void;
  readonly watchLocked: (listener: (isLocked: boolean) => void) => { readonly now: boolean | undefined };
  /** An activation token for the press that the person has just made on this program. */
  readonly token: () => Promise<string | undefined>;
  readonly after: (ms: number, then: () => void) => () => void;
  /** `Date.now`. */
  readonly now: () => number;
  readonly log: (text: string) => void;
}

//
// Constants.
//

export { IN_SIGHT };

/** How long the compositor has to say whether a press counts, in ms. No word is no. */
export const JUDGE_WAIT = 1000;

/** How long the answer waits for its activation token, in ms. */
export const TOKEN_WAIT = 1200;

/** After how long a call that was not done is made again, in ms. */
export const TELL_AGAIN = 1500;

//
// The flow.
//

export function webLinkFlow(around: WebLinkSurroundings): WebLinkFlow {
  const { service, watchFeed, say, isHeld, watchHeld, watchLocked, token, after, now, log } = around;
  const listeners = new Set<() => void>();
  /** The numbers that this program ended: none of them is drawn again. */
  const over = new Set<string>();
  let item: WebLinkAsked | undefined;
  let feed: QuestionFeed | undefined;
  let isLocked: boolean | undefined;
  /** The last that the portal said is asked. */
  let asked: WebLinkAsked | undefined;
  /** The asking about the screen that has no answer yet. */
  let owed: number | undefined;
  /** The portal can be reached. Each time that it cannot, what was under way to it is over. */
  let isReached = false;
  let reach = 0;
  /** What the portal has taken of the screen, and a lock that it has not taken yet. */
  let toldLocked: boolean | undefined;
  let isLockOwed = false;
  let isTelling = false;
  let isScreenFailSaid = false;
  let isUpSaid = false;
  let drawing = 0;
  let isDrawn = false;
  let isWaited = false;
  /** When the half second was over. */
  let armedAt = 0;
  let stopWaiting = () => {};
  let sending: { readonly number: string; readonly index: number | undefined; readonly press: number; isSent: boolean; stop?: () => void } | undefined;
  let cameAsked: boolean | undefined;
  let view: WebLinkView | undefined;

  const isSeen = () => item !== undefined && !isHeld() && feed?.mayShow === true && feed.up === item.number;

  const restartWait = () => {
    stopWaiting();
    drawing += 1;
    isDrawn = false;
    isWaited = false;
  };

  const publish = () => {
    const isAsked = feed?.isAsked === true;
    cameAsked = isSeen() ? (cameAsked ?? isAsked) : undefined;
    view = isSeen() ? { asked: item!, isAsked, isSaid: !cameAsked, drawing } : undefined;
    listeners.forEach((listener) => listener());
  };

  /** How the screen is told: without the compositor's feed, as locked. */
  const screenNow = () => (feed ? isLocked : true);

  const sayScreen = () => {
    const now = screenNow();
    if (isTelling || !isReached || now === undefined) {
      return;
    }
    const is = isLockOwed || now;
    // (An asking is answered by how the screen is now, never by a lock that is over.)
    const check = is === now ? owed : undefined;
    if (!isLockOwed && check === undefined && toldLocked === is) {
      return;
    }
    isTelling = true;
    const of = reach;
    void service.screen(is, check).then(({ kind }) => {
      if (of !== reach) {
        return;
      }
      if (kind === "notDone") {
        if (!isScreenFailSaid) {
          isScreenFailSaid = true;
          log("[links] the portal was not told how the screen is");
        }
        // What is then to be told is looked at anew: a lock that came meanwhile goes first.
        return void after(TELL_AGAIN, () => {
          if (of === reach) {
            isTelling = false;
            sayScreen();
          }
        });
      }
      isTelling = false;
      isScreenFailSaid = false;
      toldLocked = is;
      isLockOwed &&= !is;
      if (owed === check) {
        owed = undefined;
      }
      sayScreen();
    });
  };

  /** A no, or an end with nothing: said again until the portal has taken it, or cannot be reached. */
  const close = (number: string, what: string, isAgain = false) => {
    const of = reach;
    void service.close(number).then(({ kind }) => {
      if (of === reach && kind === "notDone") {
        if (!isAgain) {
          log(`[links] the portal was not told ${what}`);
        }
        after(TELL_AGAIN, () => of === reach && close(number, what, true));
      }
    });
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
      isUpSaid = say({ question: "up", number: item.number, app: item.browser, token: item.token });
    }
  };

  /** The answer under way, if any, is not given. */
  const drop = () => {
    sending?.stop?.();
    sending = undefined;
  };

  const clear = () => {
    drop();
    if (item && isUpSaid) {
      say({ question: "down", number: item.number });
    }
    isUpSaid = false;
    item = undefined;
    cameAsked = undefined;
    restartWait();
  };

  /** Done with this one. */
  const end = () => {
    over.add(item!.number);
    clear();
    publish();
  };

  /** Takes up what is asked, where the screen is known to be open. */
  const raise = () => {
    if (!asked || item || over.has(asked.number)) {
      return;
    }
    if (isLocked) {
      // It is not drawn behind the lock, nor later.
      over.add(asked.number);
      close(asked.number, "that the screen is locked");
    } else if (isLocked === false) {
      item = asked;
      restartWait();
      sayUp();
    }
  };

  const take = (told: WebLinkTold | undefined) => {
    if (!told) {
      // The portal cannot be reached: it forgets what it asked, and what it was told.
      isReached = false;
      reach += 1;
      toldLocked = undefined;
      owed = undefined;
      isLockOwed = false;
      isTelling = false;
    } else {
      isReached = true;
      if (told.check !== undefined) {
        owed = told.check;
      }
      sayScreen();
    }
    asked = told?.question;
    if (item && asked?.number !== item.number) {
      clear();
    }
    raise();
    publish();
  };

  const see = (told: QuestionFeed | undefined) => {
    const was = isSeen();
    const wasHidden = feed?.hidden;
    if (!told) {
      isUpSaid = false;
    }
    const isGone = feed !== undefined && told === undefined;
    const isBack = feed === undefined && told !== undefined;
    feed = told;
    if (isGone) {
      // Told as a lock, which is not taken back before the portal has it.
      isLockOwed ||= isReached;
      drop();
      restartWait();
    }
    if (isGone || isBack) {
      sayScreen();
    }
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
  };

  const locked = (is: boolean) => {
    if (is === isLocked) {
      return;
    }
    isLocked = is;
    isLockOwed ||= is && isReached;
    sayScreen();
    if (is && item) {
      close(item.number, "that the screen is locked");
      end();
    }
    raise();
    publish();
  };

  /** The activation token of the press, or none: the answer does not wait long for it. */
  const tokenInTime = () =>
    new Promise<string | undefined>((resolve) => {
      const stop = after(TOKEN_WAIT, () => resolve(undefined));
      token().then(
        (given) => (stop(), resolve(given)),
        (error: Error) => (stop(), log(`[links] no activation token: ${error.message}`), resolve(undefined)),
      );
    });

  const answer = async (of: object, number: string, app: string) => {
    const given = await tokenInTime();
    // A question that ended meanwhile has its answer no more.
    if (sending !== of) {
      return;
    }
    const result = await service.answer(number, app, given);
    if (sending !== of) {
      return;
    }
    sending = undefined;
    if (result.kind === "notDone") {
      log(`[links] the answer did not go through: ${result.reason}`);
      restartWait();
      return publish();
    }
    end();
  };

  /** The compositor's word on the press that is under way. */
  const judged = (of: object, isCounted: boolean, why = "the compositor says that it does not count") => {
    if (sending !== of || sending.isSent) {
      return;
    }
    const mine = sending;
    mine.stop?.();
    if (!isCounted) {
      log(`[links] a press did not count: ${why}`);
      sending = undefined;
      restartWait();
      return publish();
    }
    mine.isSent = true;
    if (mine.index === undefined) {
      close(mine.number, "of the no");
      return end();
    }
    void answer(mine, mine.number, item!.apps[mine.index]!.id);
  };

  const send = (input: InputBegan | undefined, index: number | undefined) => {
    const why = pressRefusal({ isSeen: isSeen(), isDrawn, isWaited, isSending: sending !== undefined }, input, armedAt)
      ?? (index !== undefined && !item!.apps[index]?.canOpen ? "what it chose cannot be opened" : undefined);
    if (why) {
      return log(`[links] a press was not taken: ${why}`);
    }
    const mine = { number: item!.number, index, press: nextPress(), isSent: false, stop: undefined as (() => void) | undefined };
    sending = mine;
    mine.stop = after(JUDGE_WAIT, () => judged(mine, false, "no word of the compositor on it in time"));
    if (!say({ question: "answered", number: mine.number, press: mine.press })) {
      judged(mine, false, "the compositor could not be asked");
    }
  };

  feed = watchFeed(see).now;
  isLocked = watchLocked(locked).now;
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
  service.watch(take);

  return {
    view: () => view,
    stands: () => item !== undefined,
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
    open: (index, input) => send(input, index),
    cancel: (input) => send(input, undefined),
  };
}
