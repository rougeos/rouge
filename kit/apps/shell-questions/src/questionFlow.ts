// The rules of the system's question (questions.tsx): when it is drawn, when a press on it counts,
// and what is said to the two that have to know, the service that keeps the answer
// (com.rougeos.Permissions) and the compositor, which alone knows whether the person asked for it.
//
// - Only a question of a known kind (`alone`, one thing the app wants now, never takes the keyboard by
//   itself, as nobody asked for it by opening the app), and only once the compositor says it may be seen
//   and has it as the one that is up.
// - The service is told Shown once the card is drawn, and nothing is answered before it says done.
// - A press counts half a second after the card is drawn. The half second starts again when what the
//   card asks changes and after it could not be seen. An early press is dropped, never kept.
// - The compositor is told `answered` only after the service has the person's yes, and `down` for
//   every other end. It keeps the start's token meanwhile.
import type { PermissionEnd, PermissionQuestion, PermissionQuestions } from "@rouge-kit/system";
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
  readonly change: (word: string, isAllowed: boolean) => void;
  /** Open, or Done: what the switches say. */
  readonly answer: () => void;
  /** The other button: Don't Allow for an `alone` question, else as `close`. */
  readonly refuse: () => void;
  /** Escape: nothing is kept, but for an `alone` question, where the service keeps a no. */
  readonly close: () => void;
}

export interface QuestionSurroundings {
  readonly service: PermissionQuestions;
  readonly watchFeed: (listener: (feed: QuestionFeed | undefined) => void) => { readonly now: QuestionFeed | undefined };
  readonly say: (line: QuestionLine) => void;
  readonly after: (ms: number, then: () => void) => () => void;
  readonly log: (text: string) => void;
}

//
// Constants.
//

/** How long the card is in sight before a press counts, in ms. */
export const IN_SIGHT = 500;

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
  const { service, watchFeed, say, after, log } = around;
  const listeners = new Set<() => void>();
  /** The numbers that are over: none of them is drawn again. */
  const over = new Set<string>();
  let question: PermissionQuestion | undefined;
  let allowed = new Set<string>();
  let shown: "no" | "asking" | "done" = "no";
  let isUpSaid = false;
  let isBusy = false;
  let isFailed = false;
  let drawing = 0;
  let isDrawn = false;
  let isWaited = false;
  let stopWaiting = () => {};
  /** What the watch said while a yes or a close was under way. */
  let held: { readonly question: PermissionQuestion | undefined } | undefined;
  let view: QuestionView | undefined;
  let feed: QuestionFeed | undefined;

  const isSeen = () => question !== undefined && feed?.mayShow === true && feed.up === question.number;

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

  const sayUp = () => {
    if (question && feed && !isUpSaid) {
      isUpSaid = true;
      say({ question: "up", number: question.number, app: question.id, token: question.token });
    }
  };

  const sayDown = () => {
    if (question && isUpSaid) {
      say({ question: "down", number: question.number });
    }
  };

  const clear = () => {
    startAgain();
    question = undefined;
    shown = "no";
    isUpSaid = false;
    isFailed = false;
  };

  /** This question is over for this program, whatever the service still has of it. */
  const drop = () => {
    sayDown();
    over.add(question!.number);
    clear();
  };

  const take = (next: PermissionQuestion | undefined) => {
    const kept = next && next.kind !== "not-known" && !over.has(next.number) ? next : undefined;
    if (question && kept?.number !== question.number) {
      sayDown();
      clear();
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
    }
    question = kept;
    sayUp();
    publish();
  };

  const see = (next: QuestionFeed | undefined) => {
    const was = isSeen();
    if (!next) {
      // Nothing is heard of what was said: it is said again to a feed that comes back.
      isUpSaid = false;
    }
    feed = next;
    if (was !== isSeen()) {
      startAgain();
    }
    sayUp();
    publish();
  };

  const isArmed = () => isSeen() && isDrawn && isWaited && shown === "done" && !isBusy;

  const ended = (number: string, isYes: boolean, end: PermissionEnd) => {
    isBusy = false;
    if (question?.number === number) {
      if (end.kind === "done") {
        if (isYes) {
          say({ question: "answered", number });
        }
        // After `answered` this takes nothing back. It is for a compositor that did not take it, as
        // with a press elsewhere meanwhile: the question must not stay as the one that is up.
        drop();
      } else if (end.kind === "gone") {
        drop();
      } else {
        log(`[questions] the ${isYes ? "answer" : "close"} did not go through: ${end.kind === "notDone" ? end.reason : "not known"}`);
        isFailed = true;
      }
    }
    const next = held;
    held = undefined;
    if (next) {
      take(next.question);
    } else {
      publish();
    }
  };

  const send = (isYes: boolean, isKept: boolean) => {
    if (!isArmed()) {
      return;
    }
    const { number, permissions } = question!;
    isBusy = true;
    isFailed = false;
    const words = permissions.filter((p) => DRAWN_WORDS.includes(p.word));
    const sent = !isKept
      ? service.close(number)
      : service.answer(number, words.map((p) => ({ word: p.word, isYes: isYes && (question!.kind === "alone" || allowed.has(p.word)) })));
    publish();
    void sent.then((end) => ended(number, isYes, end));
  };

  feed = watchFeed(see).now;
  service.watch((next) => {
    if (isBusy) {
      held = { question: next };
    } else {
      take(next);
    }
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
      });
      if (shown !== "no") {
        return;
      }
      shown = "asking";
      const { number } = question!;
      void service.shown(number).then((end) => {
        if (question?.number !== number) {
          return;
        }
        if (end.kind === "done") {
          shown = "done";
        } else {
          if (end.kind !== "gone") {
            log(`[questions] the service was not told that the question is shown: ${end.kind === "notDone" ? end.reason : "not known"}`);
          }
          drop();
          publish();
        }
      });
    },
    change: (word, isAllowed) => {
      if (isArmed()) {
        allowed = new Set(isAllowed ? [...allowed, word] : [...allowed].filter((w) => w !== word));
        publish();
      }
    },
    answer: () => send(true, true),
    // Don't Allow is a no that is kept; Don't Open and Not Now keep nothing.
    refuse: () => send(false, question?.kind === "alone"),
    close: () => send(false, false),
  };
}

/** What the card asks and tells: all of the question but the token, which is not drawn. */
function asks({ token, ...rest }: PermissionQuestion): string {
  return JSON.stringify(rest);
}
