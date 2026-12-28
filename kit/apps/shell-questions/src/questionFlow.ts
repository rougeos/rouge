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
// - What the watch says counts at once for what is seen. The compositor is told `answered` only after
//   the service has the person's yes: that line alone waits for the reply, two seconds at most once
//   the watch has moved on, and the next question is said no sooner. `down` is for every end.
import type { PermissionEnd, PermissionQuestion, PermissionQuestions } from "@rouge-kit/system";
import type { InputBegan } from "@rouge-kit/react/platform";
import type { QuestionFeed, QuestionLine } from "@rouge-kit/shell-feed";

//
// Types.
//

export interface QuestionView {
  readonly question: PermissionQuestion;
  /** The person's own press started the app, and this is its start's question: the card takes the
   *  keyboard as it shows. */
  readonly isAsked: boolean;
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

/** How long the card is in sight before a press counts, in ms. */
export const IN_SIGHT = 500;

/** How long `answered` waits for the service's reply once the watch has moved on, in ms. */
export const REPLY_WAIT = 2000;

/** What can be asked alone: the card's title is about it. */
const ALONE_WORDS: readonly string[] = ["microphone"];

/** The words that have a row here; any other is left out of the answer, which is a no. */
export const DRAWN_WORDS: readonly string[] = ["files", "camera", "microphone", "location", "notifications", "background"];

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
  const { service, watchFeed, say, after, now, log } = around;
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
  /** The yes or the close that is under way. `isUpSaid`: of its question, for when the watch moved on. */
  let sending: { readonly number: string; readonly isYes: boolean; isUpSaid: boolean; stop?: () => void } | undefined;
  /** Lines of an end that could not be written yet. */
  let owed: QuestionLine[] = [];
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
    view = isSeen()
      ? {
          question: question!,
          isAsked,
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
    shown = "no";
    isHidden = false;
    isUpSaid = false;
    isFailed = false;
  };

  /** The answer under way is over for this program: `answered` if it was a yes that is kept, then
   *  `down`. */
  const settle = (isKept: boolean) => {
    const { number, isYes, isUpSaid: wasUpSaid, stop } = sending!;
    stop?.();
    over.add(number);
    if (isKept && isYes) {
      tell({ question: "answered", number });
    }
    // After `answered` this takes nothing back. It is for a compositor that did not take it, as
    // with a press elsewhere meanwhile: the question must not stay as the one that is up.
    if (wasUpSaid) {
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
    publish();
  };

  const isArmed = (input: InputBegan | undefined) =>
    isSeen() && isDrawn && isWaited && shown === "done" && !sending && input !== undefined && !input.isRepeat && input.at >= armedAt;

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

  const send = (input: InputBegan | undefined, isYes: boolean, isKept: boolean) => {
    if (!isArmed(input)) {
      return;
    }
    const { number, permissions } = question!;
    const mine = { number, isYes, isUpSaid: false };
    sending = mine;
    isFailed = false;
    const words = permissions.filter((p) => DRAWN_WORDS.includes(p.word));
    const sent = !isKept
      ? service.close(number)
      : service.answer(number, words.map((p) => ({ word: p.word, isYes: isYes && (question!.kind === "alone" || allowed.has(p.word)) })));
    publish();
    void sent.then((end) => ended(mine, end));
  };

  feed = watchFeed(see).now;
  service.watch(take);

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
