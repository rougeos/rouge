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
// - A lock ends the question: it is closed, and it is not drawn again.
// - The portal is told how the screen is at each change and when it asks.
import { countsFrom, IN_SIGHT } from "@rouge-kit/components/in-sight";
import type { InputBegan } from "@rouge-kit/react/platform";
import type { QuestionFeed, QuestionLine } from "@rouge-kit/shell-feed";
import type { WebLinkAsked, WebLinkQuestions, WebLinkTold } from "@rouge-kit/system/web-link-questions";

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
  /** The number of the first press that the compositor is asked about. The other questions count too, and
   *  a word on another's press must not be taken for one on ours. */
  readonly firstPress: number;
  readonly log: (text: string) => void;
}

//
// Constants.
//

export { IN_SIGHT };

/** How long the compositor has to say whether a press counts, in ms. No word is no. */
export const JUDGE_WAIT = 1000;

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
  /** The asking about the screen that has no answer yet, and whether the portal knows how it is. */
  let owed: number | undefined;
  let isKnown = false;
  let isUpSaid = false;
  let drawing = 0;
  let isDrawn = false;
  let isWaited = false;
  /** When the half second was over. */
  let armedAt = 0;
  let stopWaiting = () => {};
  let presses = around.firstPress;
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

  const tell = (end: Promise<{ readonly kind: string }>, what: string) =>
    void end.then(({ kind }) => kind === "notDone" && log(`[links] the portal was not told ${what}`));

  const sayScreen = () => {
    if (isLocked !== undefined) {
      tell(service.screen(isLocked, owed), "how the screen is");
      owed = undefined;
      isKnown = true;
    }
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

  const clear = () => {
    sending?.stop?.();
    sending = undefined;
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

  const take = (told: WebLinkTold | undefined) => {
    if (!told) {
      // The portal cannot be reached: it forgets what it asked, and what it was told.
      isKnown = false;
      owed = undefined;
    } else {
      if (told.check !== undefined) {
        owed = told.check;
      }
      if (!isKnown || owed !== undefined) {
        sayScreen();
      }
    }
    const next = told?.question && !over.has(told.question.number) ? told.question : undefined;
    if (item && next?.number !== item.number) {
      clear();
    }
    if (next && !item) {
      if (isLocked) {
        // It is not drawn behind the lock, nor later.
        over.add(next.number);
        tell(service.close(next.number), "that the screen is locked");
      } else {
        item = next;
        restartWait();
        sayUp();
      }
    }
    publish();
  };

  const see = (told: QuestionFeed | undefined) => {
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
  };

  const locked = (is: boolean) => {
    if (is === isLocked) {
      return;
    }
    isLocked = is;
    sayScreen();
    if (is && item) {
      tell(service.close(item.number), "that the screen is locked");
      end();
    }
  };

  const answer = async (of: object, number: string, app: string) => {
    let given: string | undefined;
    try {
      given = await token();
    } catch (error) {
      log(`[links] no activation token: ${(error as Error).message}`);
    }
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
  const judged = (of: object, isCounted: boolean) => {
    if (sending !== of || sending.isSent) {
      return;
    }
    const mine = sending;
    mine.stop?.();
    if (!isCounted) {
      sending = undefined;
      restartWait();
      return publish();
    }
    mine.isSent = true;
    if (mine.index === undefined) {
      tell(service.close(mine.number), "of the no");
      return end();
    }
    void answer(mine, mine.number, item!.apps[mine.index]!.id);
  };

  const send = (input: InputBegan | undefined, index: number | undefined) => {
    if (!isSeen() || !isDrawn || !isWaited || sending || !countsFrom(input, armedAt) || (index !== undefined && !item!.apps[index]?.canOpen)) {
      return;
    }
    const mine = { number: item!.number, index, press: ++presses, isSent: false, stop: undefined as (() => void) | undefined };
    sending = mine;
    mine.stop = after(JUDGE_WAIT, () => judged(mine, false));
    if (!say({ question: "answered", number: mine.number, press: mine.press })) {
      judged(mine, false);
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
