// The rules of the system's question (questions.tsx): when it is drawn, when a press on it counts,
// and what is said to the two that have to know, the service that keeps the answer
// (com.rougeos.Permissions) and the compositor, which alone knows whether the person asked for it.
//
// - Only a question of a known kind (`alone`, one thing the app wants now that has a title here,
//   never takes the keyboard by itself, as nobody asked for it by opening the app), and only once the
//   compositor says it may be seen and has it as the one that is up.
// - The service is told Shown once the card is drawn, and nothing is answered before it says done.
//   Any other end leaves the question to the watch: a line that still has it draws it again.
// - A press counts if it went down half a second or more after the card was drawn, and a held key
//   that comes again never does: a button or a key held from before answers nothing. The half second
//   starts again when what the card asks changes and after it could not be seen. An early press is
//   dropped, never kept.
// - The service hears of a press only after the compositor, asked with `answered`, says that it
//   counts: it alone knows by its own clock when the press began and what was there. Else nothing is
//   sent and the card is armed anew.
// - What the watch says counts at once for what is seen. The service's reply is waited for two seconds
//   at most once the watch has moved on, and the next question is said no sooner. `down` is for every
//   end, with `saved` for a yes that is kept and lets a start go on. One to a question that stands
//   `alone` opens no app: it runs already.
import { IN_SIGHT } from "@rouge-kit/components/in-sight";
import type { PermissionEnd, PermissionQuestion, PermissionQuestions } from "@rouge-kit/system";
import type { InputBegan } from "@rouge-kit/react/platform";
import type { QuestionFeed, QuestionLine, WaitingPlace } from "@rouge-kit/shell-feed";
import { nextPress } from "./pressNumber.ts";
import { pressRefusal } from "./pressRefusal.ts";

//
// Types.
//

export interface QuestionView {
  readonly question: PermissionQuestion;
  /** The person's own press started the app, and this is its start's question: the card takes the
   *  keyboard as it shows. */
  readonly isAsked: boolean;
  /** It came by itself, with no keyboard, so a screen reader is told that a question waits. One that
   *  loses the keyboard while it stands was read as it came. */
  readonly isSaid: boolean;
  /** How often the key that goes to what waits has led to it: the card takes the focus each time. */
  readonly reached: number;
  /** Return says yes: only for a confirmed maker, nothing to warn of, and a start the person made. */
  readonly isDefault: boolean;
  readonly allowed: ReadonlySet<string>;
  /** The last yes or close did not go through; the question stands. */
  readonly isFailed: boolean;
  /** Another with each card whose half second has to start: `drawn` is told this number. */
  readonly drawing: number;
}

export interface QuestionFlow {
  readonly view: () => QuestionView | undefined;
  readonly subscribe: (listener: () => void) => () => void;
  /** A question stands, seen or not, or one is being answered: another question of the system's waits,
   *  as the compositor knows one at a time (linkFlow.ts). */
  readonly isTaken: () => boolean;
  /** The card of this `drawing` is with the display server. */
  readonly drawn: (drawing: number) => void;
  readonly change: (word: string, isAllowed: boolean, input: InputBegan | undefined) => void;
  /** Open, or Done: what the switches say. */
  readonly answer: (input: InputBegan | undefined) => void;
  /** The other button: Don't Allow for an `alone` question, else as `close`. */
  readonly refuse: (input: InputBegan | undefined) => void;
  /** Escape: nothing is kept, but for an `alone` question, where the service keeps a no. */
  readonly close: (input: InputBegan | undefined) => void;
}

export interface QuestionSurroundings {
  readonly service: PermissionQuestions;
  readonly watchFeed: (listener: (feed: QuestionFeed | undefined) => void) => { readonly now: QuestionFeed | undefined };
  readonly watchKey: (listener: (place: WaitingPlace) => void) => void;
  /** False: it was not written. */
  readonly say: (line: QuestionLine) => boolean;
  readonly after: (ms: number, then: () => void) => () => void;
  /** `Date.now`. */
  readonly now: () => number;
  readonly log: (text: string) => void;
}

//
// Constants.
//

export { IN_SIGHT };

/** How long the service's reply is waited for once the watch has moved on, in ms. */
export const REPLY_WAIT = 2000;

/** How long the compositor has to say whether a press counts, in ms. No word is no. */
export const JUDGE_WAIT = 1000;

/** What can be asked alone: the card's title is about it. */
const ALONE_WORDS: readonly string[] = ["microphone"];

/** The words that have a row here; any other is left out of the answer, which is a no. */
export const DRAWN_WORDS: readonly string[] = ["files", "camera", "microphone", "reauthentication", "location", "notifications", "background"];

/** What a folder's own switch is called in what is allowed (T2891; not yet sent to the service). */
export const folderWord = (name: string): string => `folder:${name}`;

//
// The image's switch.
//

/** Whether the image's Flatpak ceiling (os/docs/flatpak-ceiling.md) has any `ask` line. Without one
 *  no start waits for a question, and the desktop connects to nothing and draws nothing. */
export function isAsking(ceiling: string | undefined): boolean {
  return ceiling !== undefined && /^ask +\S/m.test(ceiling);
}

//
// The flow.
//

export function questionFlow(around: QuestionSurroundings): QuestionFlow {
  const { service, watchFeed, watchKey, say, after, now, log } = around;
  const listeners = new Set<() => void>();
  /** The numbers that this program ended: none of them is drawn again. */
  const over = new Set<string>();
  let question: PermissionQuestion | undefined;
  let allowed = new Set<string>();
  let shown: "no" | "asking" | "done" = "no";
  /** Another with each Shown, so that the end of an older call changes nothing. */
  let showing = 0;
  /** Shown did not go through: no card until the watch speaks again. */
  let isHidden = false;
  let isUpSaid = false;
  let isFailed = false;
  let drawing = 0;
  let isDrawn = false;
  let isWaited = false;
  /** When the half second was over. */
  let armedAt = 0;
  let stopWaiting = () => {};
  /** The press that is under way: first the compositor is asked whether it counts (`press`, its
   *  number here), then the service is told (`isSent`). `isUpSaid`: of its question, for when the
   *  watch moved on. */
  let sending: { readonly number: string; readonly isStart: boolean; readonly isYes: boolean; readonly isKept: boolean; readonly press: number; isSent: boolean; isUpSaid: boolean; stop?: () => void } | undefined;
  /** Lines of an end that could not be written yet. */
  let owed: QuestionLine[] = [];
  /** Whether the question had the keyboard as it came to be seen. */
  let cameAsked: boolean | undefined;
  let reached = 0;
  let view: QuestionView | undefined;
  let feed: QuestionFeed | undefined;

  const isSeen = () => question !== undefined && !isHidden && feed?.mayShow === true && feed.up === question.number;

  const startAgain = () => {
    stopWaiting();
    drawing += 1;
    isDrawn = false;
    isWaited = false;
  };

  const publish = () => {
    const isAsked = feed?.isAsked === true && question?.kind !== "alone";
    cameAsked = isSeen() ? (cameAsked ?? isAsked) : undefined;
    reached = isSeen() ? reached : 0;
    view = isSeen()
      ? {
          question: question!,
          isAsked,
          isSaid: !cameAsked,
          reached,
          isDefault: isAsked && question!.maker !== "not_confirmed" && question!.risks.length === 0,
          allowed,
          isFailed,
          drawing,
        }
      : undefined;
    listeners.forEach((listener) => listener());
  };

  const tell = (line: QuestionLine) => {
    if (!say(line)) {
      owed.push(line);
    }
  };

  const sayUp = () => {
    // The next question waits for the end of the one that was answered.
    if (question && feed && !isUpSaid && (!sending || sending.number === question.number)) {
      // (Set first: what the compositor says back may come before `say` returns.)
      isUpSaid = true;
      isUpSaid = say({ question: "up", number: question.number, app: question.id, token: question.token });
    }
  };

  const clear = () => {
    startAgain();
    showing += 1;
    question = undefined;
    cameAsked = undefined;
    reached = 0;
    shown = "no";
    isHidden = false;
    isUpSaid = false;
    isFailed = false;
  };

  /** The answer under way is over for this program: `answered` if it was a yes that is kept, then
   *  `down`. */
  const settle = (isKept: boolean) => {
    const { number, isStart, isYes, isUpSaid: wasUpSaid, stop } = sending!;
    stop?.();
    over.add(number);
    if (isKept && isYes && isStart) {
      tell({ question: "down", number, saved: true });
    } else if (wasUpSaid) {
      tell({ question: "down", number });
    }
    // Last: the next question is said after these lines.
    sending = undefined;
    if (question?.number === number) {
      clear();
    }
  };

  /** A question of another number, or none, takes the place of this one. */
  const leave = () => {
    if (sending && sending.number === question!.number && !sending.isSent) {
      // The service was told nothing of it.
      sending.stop?.();
      sending = undefined;
    }
    if (sending && sending.number === question!.number) {
      sending.isUpSaid = isUpSaid;
      sending.stop = after(REPLY_WAIT, () => {
        settle(false);
        sayUp();
        publish();
      });
    } else if (isUpSaid) {
      tell({ question: "down", number: question!.number });
    }
    clear();
  };

  const take = (next: PermissionQuestion | undefined) => {
    const isDrawable = next !== undefined && next.kind !== "not-known"
      && (next.kind !== "alone" || (next.permissions.length === 1 && ALONE_WORDS.includes(next.permissions[0]!.word)));
    const kept = isDrawable && !over.has(next.number) ? next : undefined;
    if (question && kept?.number !== question.number) {
      leave();
    }
    if (!kept) {
      return publish();
    }
    if (!question) {
      allowed = new Set(kept.permissions.filter((p) => p.isOn && DRAWN_WORDS.includes(p.word)).map((p) => p.word));
      startAgain();
    } else if (asks(kept) !== asks(question)) {
      const before = new Set(question.permissions.map((p) => p.word));
      allowed = new Set(kept.permissions.filter((p) => (before.has(p.word) ? allowed.has(p.word) : p.isOn && DRAWN_WORDS.includes(p.word))).map((p) => p.word));
      startAgain();
    } else if (isHidden) {
      startAgain();
    }
    isHidden = false;
    question = kept;
    sayUp();
    publish();
  };

  const see = (next: QuestionFeed | undefined) => {
    const was = isSeen();
    const wasHidden = feed?.hidden;
    if (!next) {
      // Nothing is heard of what was said: it is said again to a feed that comes back.
      isUpSaid = false;
      owed = [];
    }
    feed = next;
    if (was !== isSeen() || (next !== undefined && wasHidden !== undefined && next.hidden !== wasHidden)) {
      startAgain();
    }
    const late = owed;
    owed = [];
    late.forEach(tell);
    sayUp();
    if (sending && next?.judged?.press === sending.press) {
      judged(sending, next.judged.counts);
    }
    publish();
  };

  const isArmed = (input: InputBegan | undefined) => {
    const why = pressRefusal({ isSeen: isSeen(), isDrawn, isWaited, isSending: sending !== undefined }, input, armedAt)
      ?? (shown === "done" ? undefined : "the service has not yet taken that the question is shown");
    if (why) {
      log(`[questions] a press was not taken: ${why}`);
    }
    return why === undefined;
  };

  const ended = (of: object, end: PermissionEnd) => {
    if (sending !== of) {
      return;
    }
    const { number, isYes } = sending;
    if (end.kind === "done" || end.kind === "gone") {
      if (question?.number === number) {
        sending.isUpSaid = isUpSaid;
      }
      settle(end.kind === "done");
    } else {
      log(`[questions] the ${isYes ? "answer" : "close"} did not go through: ${end.kind === "notDone" ? end.reason : "not known"}`);
      if (question?.number === number) {
        sending = undefined;
        isFailed = true;
      } else {
        settle(false);
      }
    }
    sayUp();
    publish();
  };

  /** The compositor's word on the press that is under way. */
  const judged = (of: object, isCounted: boolean, why = "the compositor says that it does not count") => {
    if (sending !== of || sending.isSent) {
      return;
    }
    const mine = sending;
    mine.stop?.();
    if (!isCounted) {
      log(`[questions] a press did not count: ${why}`);
      sending = undefined;
      startAgain();
      return publish();
    }
    mine.isSent = true;
    const { kind, permissions } = question!;
    const words = permissions.filter((p) => DRAWN_WORDS.includes(p.word));
    const sent = !mine.isKept
      ? service.close(mine.number)
      : service.answer(mine.number, words.map((p) => ({ word: p.word, isYes: mine.isYes && (kind === "alone" || allowed.has(p.word)) })));
    publish();
    void sent.then((end) => ended(mine, end));
  };

  const send = (input: InputBegan | undefined, isYes: boolean, isKept: boolean) => {
    if (!isArmed(input)) {
      return;
    }
    const { number } = question!;
    const mine = { number, isStart: question!.kind !== "alone", isYes, isKept, press: nextPress(), isSent: false, isUpSaid: false, stop: undefined as (() => void) | undefined };
    sending = mine;
    isFailed = false;
    mine.stop = after(JUDGE_WAIT, () => judged(mine, false, "no word of the compositor on it in time"));
    publish();
    if (!say({ question: "answered", number, press: mine.press })) {
      judged(mine, false, "the compositor could not be asked");
    }
  };

  feed = watchFeed(see).now;
  watchKey((place) => {
    if (place === "question" && isSeen()) {
      reached += 1;
      publish();
    }
  });
  service.watch(take);

  return {
    view: () => view,
    isTaken: () => question !== undefined || sending !== undefined,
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
      if (shown !== "no") {
        return;
      }
      shown = "asking";
      const mine = ++showing;
      void service.shown(question!.number).then((end) => {
        if (mine !== showing) {
          return;
        }
        if (end.kind === "done") {
          shown = "done";
        } else {
          if (end.kind !== "gone") {
            log(`[questions] the service was not told that the question is shown: ${end.kind === "notDone" ? end.reason : "not known"}`);
          }
          shown = "no";
          isHidden = true;
          publish();
        }
      });
    },
    change: (word, isAllowed, input) => {
      if (isArmed(input)) {
        allowed = new Set(isAllowed ? [...allowed, word] : [...allowed].filter((w) => w !== word));
        publish();
      }
    },
    answer: (input) => send(input, true, true),
    // Don't Allow is a no that is kept; Don't Open and Not Now keep nothing.
    refuse: (input) => send(input, false, question?.kind === "alone"),
    close: (input) => send(input, false, false),
  };
}

/** What the card asks and tells: all of the question but the token, which is not drawn. */
function asks({ token, ...rest }: PermissionQuestion): string {
  return JSON.stringify(rest);
}
