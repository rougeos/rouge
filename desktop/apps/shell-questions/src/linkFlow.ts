// The rules of the question whether an app may be linked to a development environment (T2357; D457,
// D432). It is put to the person as the system's other question is (questionFlow.ts), on the same
// surface and with the same words to the compositor, so what holds there holds here: it takes no
// keyboard by itself, it is not drawn behind the lock, the key to what waits goes to it, and a press
// counts only once the compositor says that it began half a second or more after the dialog was in
// sight.
//
// - What the service lists as asking is the one way in. One dialog at a time, one for an app. A request
//   that the service takes back takes its dialog with it, and a renamed environment is named anew.
// - A press belongs to what was on the card when it was made. One that the compositor has not judged
//   yet when the card changes is dropped: it never takes an environment the person did not see.
// - It waits while another question of the system's stands: the compositor knows one at a time. An app
//   that was linked from that question, at its start (D585), is not asked about again.
// - "Link" and "Don't Link" answer. Escape and the close button are neither: the service is told that
//   it was closed. A "Don't Link" or a close that could not be said closes all the same.
// - A link that was made is said, with what to do next. An app with a window open is offered a new
//   start, which its folders wait for: the compositor asks its windows to close, the app asks whatever
//   it asks, and it is started once its windows are gone. The dialog goes at that press, as it would
//   cover the app's own question. An app that stays is left as it is.
// - A refusal that the person can do nothing about closes the dialog and is a line in the log.
import { IN_SIGHT } from "@rouge-kit/components/in-sight";
import type { InputBegan } from "@rouge-kit/react/platform";
import type { QuestionFeed, QuestionLine, WaitingPlace } from "@rouge-kit/shell-feed";
import type { Environment, Environments, LinkEnd, LinkRequests } from "@rouge-kit/system/environments";
import { nextPress } from "./pressNumber.ts";
import { pressRefusal } from "./pressRefusal.ts";

//
// Types.
//

/** Why the last answer changed nothing, as far as the person is told. */
export type LinkFailure = "notSaved" | "notLinked" | "notKnown" | "noEnvironment";

export interface LinkView {
  /** What the compositor knows this dialog by. */
  readonly number: string;
  readonly app: string;
  /** `linked`: the link is made, and the dialog says what to do next. */
  readonly stage: "asking" | "linked";
  readonly environments: readonly Environment[];
  /** The one that "Link" takes, or took. */
  readonly chosen: Environment;
  /** The app has a window. */
  readonly isOpen: boolean;
  readonly failure: LinkFailure | undefined;
  /** How often the key that goes to what waits has led to it: the card takes the focus each time. */
  readonly reached: number;
  /** Another with each dialog whose half second has to start: `drawn` is told this number. */
  readonly drawing: number;
}

export interface LinkFlow {
  /** A dialog stands, seen or not: what waits behind the other questions waits for it too. */
  readonly isTaken: () => boolean;
  readonly view: () => LinkView | undefined;
  readonly subscribe: (listener: () => void) => () => void;
  readonly drawn: (drawing: number) => void;
  readonly choose: (environment: string, input: InputBegan | undefined) => void;
  readonly link: (input: InputBegan | undefined) => void;
  readonly refuse: (input: InputBegan | undefined) => void;
  readonly close: (input: InputBegan | undefined) => void;
  readonly startAgain: (input: InputBegan | undefined) => void;
}

export interface LinkSurroundings {
  readonly service: Environments;
  readonly watchFeed: (listener: (feed: QuestionFeed | undefined) => void) => { readonly now: QuestionFeed | undefined };
  readonly watchKey: (listener: (place: WaitingPlace) => void) => void;
  /** False: it was not written. */
  readonly say: (line: QuestionLine) => boolean;
  /** Whether another question of the system's stands, and each time that may have changed. */
  readonly isHeld: () => boolean;
  readonly watchHeld: (listener: () => void) => void;
  /** Each app that another question linked. */
  readonly watchLinked: (listener: (app: string) => void) => void;
  /** How many windows each app has; `undefined` while the compositor does not say. */
  readonly watchWindows: (listener: (windows: ReadonlyMap<string, number> | undefined) => void) => void;
  /** The compositor asks the app's windows to close, with the person's press. */
  readonly quit: (app: string) => void;
  /** What the compositor says of that order: it was not taken, or a window of the app stays. */
  readonly watchQuit: (listener: (word: "refused" | "kept" | "pressed", app: string | undefined) => void) => void;
  readonly start: (app: string) => void;
  readonly after: (ms: number, then: () => void) => () => void;
  /** `Date.now`. */
  readonly now: () => number;
  readonly log: (text: string) => void;
}

type Choice = "link" | "refuse" | "close" | "startAgain";

//
// Constants.
//

export { IN_SIGHT };

/** How long the compositor has to say whether a press counts, in ms. No word is no. */
export const JUDGE_WAIT = 1000;

/** How long an app that was asked to close is waited for before it is left as it is, in ms: as long
 *  as somebody takes over its question about unsaved work. */
export const CLOSE_WAIT = 120_000;

//
// The flow.
//

export function linkFlow(around: LinkSurroundings): LinkFlow {
  const { service, watchFeed, watchKey, say, isHeld, watchHeld, watchLinked, watchWindows, quit, watchQuit, start, after, now, log } = around;
  const listeners = new Set<() => void>();
  let requests: LinkRequests = { apps: [], environments: [] };
  /** The apps that this program is done with, for as long as the service still lists them. */
  const over = new Set<string>();
  let item: { readonly number: string; readonly app: string; stage: "asking" | "linked"; environments: readonly Environment[]; chosen: Environment; failure: LinkFailure | undefined } | undefined;
  let numbers = 0;
  let windows: ReadonlyMap<string, number> | undefined;
  let feed: QuestionFeed | undefined;
  let isUpSaid = false;
  let drawing = 0;
  let isDrawn = false;
  let isWaited = false;
  /** When the half second was over. */
  let armedAt = 0;
  let stopWaiting = () => {};
  /** The press that is under way: first the compositor is asked whether it counts, then the service
   *  is told (`isSent`). */
  let sending: { readonly choice: Choice; readonly press: number; isSent: boolean; stop?: () => void } | undefined;
  let reached = 0;
  /** The app that closes to be started again. */
  let closing: { readonly app: string; readonly stop: () => void } | undefined;
  let view: LinkView | undefined;

  const isSeen = () => item !== undefined && !isHeld() && feed?.mayShow === true && feed.up === item.number;

  const restartWait = () => {
    stopWaiting();
    drawing += 1;
    isDrawn = false;
    isWaited = false;
  };

  const publish = () => {
    reached = isSeen() ? reached : 0;
    view = isSeen() ? { ...item!, isOpen: (windows?.get(item!.app) ?? 0) > 0, reached, drawing } : undefined;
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

  /** The next that asks, if none is up. */
  const next = () => {
    const app = item ? undefined : requests.apps.find((one) => !over.has(one));
    const [first] = requests.environments;
    if (app !== undefined && first) {
      numbers += 1;
      item = { number: `link-${numbers}`, app, stage: "asking", environments: requests.environments, chosen: first, failure: undefined };
      restartWait();
    }
    if (item) {
      sayUp();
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
    reached = 0;
    restartWait();
  };

  /** Drops a press that the service was not told of: what it was made for is no longer on the card. */
  const dropPress = () => {
    if (sending && !sending.isSent) {
      sending.stop?.();
      sending = undefined;
    }
  };

  /** Done with this one. */
  const end = () => {
    if (requests.apps.includes(item!.app)) {
      over.add(item!.app);
    }
    clear();
    next();
    publish();
  };

  const take = (told: LinkRequests) => {
    requests = told;
    for (const app of over) {
      if (!told.apps.includes(app)) {
        over.delete(app);
      }
    }
    // (One that is being answered waits for the reply, and a made link has its own to say.)
    if (item?.stage === "asking" && !sending?.isSent) {
      if (!told.apps.includes(item.app) || told.environments.length === 0) {
        if (told.environments.length === 0 && told.apps.includes(item.app)) {
          log("[links] an app asks, and there is no environment to link it to");
        }
        clear();
      } else if (JSON.stringify(told.environments) !== JSON.stringify(item.environments)) {
        const chosen = told.environments.find(({ id }) => id === item!.chosen.id) ?? told.environments[0]!;
        item = { ...item, environments: told.environments, chosen };
        dropPress();
        restartWait();
      }
    }
    // What is said of a made link follows its environment's name, and goes with the environment.
    if (item?.stage === "linked") {
      const chosen = told.environments.find(({ id }) => id === item!.chosen.id);
      if (!chosen) {
        clear();
      } else if (chosen.name !== item.chosen.name) {
        item = { ...item, chosen };
        dropPress();
        restartWait();
      }
    }
    next();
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

  const isArmed = (input: InputBegan | undefined) => {
    const why = pressRefusal({ isSeen: isSeen(), isDrawn, isWaited, isSending: sending !== undefined }, input, armedAt);
    if (why) {
      log(`[links] a press was not taken: ${why}`);
    }
    return why === undefined;
  };

  const failed = (result: LinkEnd, choice: Choice) => {
    if (result.kind === "done") {
      return;
    }
    if (result.kind === "never") {
      log(`[links] the answer was refused: ${result.reason}`);
      return end();
    }
    log(`[links] the answer did not go through: ${result.kind === "notKnown" ? "not known" : result.reason}`);
    const mine = item!;
    if (result.kind === "noEnvironment") {
      const environments = mine.environments.filter(({ id }) => id !== mine.chosen.id);
      const [first] = environments;
      if (!first) {
        return end();
      }
      item = { ...mine, environments, chosen: first, failure: "noEnvironment" };
    } else {
      const failure = result.kind === "notKnown" ? "notKnown" : result.kind === "notLinked" && choice === "link" ? "notLinked" : "notSaved";
      item = { ...mine, failure };
    }
    restartWait();
    publish();
  };

  const act = (choice: Choice) => {
    const mine = item!;
    if (choice === "startAgain") {
      const { app } = mine;
      closing?.stop();
      closing = { app, stop: after(CLOSE_WAIT, () => {
        closing = undefined;
        log("[links] an app did not close, and is not started again");
      }) };
      quit(app);
      return end();
    }
    if (choice === "close" && mine.stage === "linked") {
      return end();
    }
    if (choice === "close") {
      void service.dismiss(mine.app).then((result) => {
        if (result.kind !== "done") {
          log("[links] the service was not told that the dialog was closed");
        }
      });
      return end();
    }
    const { chosen } = mine;
    const sent = choice === "link" ? service.link(mine.app, chosen.id) : service.refuse(mine.app);
    publish();
    void sent.then((result) => {
      if (item?.number !== mine.number) {
        return;
      }
      sending = undefined;
      if (choice === "refuse" && result.kind !== "done") {
        log("[links] a no was not saved");
        return result.kind === "never" ? end() : failed(result, choice);
      }
      if (result.kind !== "done") {
        return failed(result, choice);
      }
      if (choice === "refuse") {
        return end();
      }
      item = { ...item, stage: "linked", chosen, failure: undefined };
      restartWait();
      publish();
    });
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
    if (mine.choice === "close" || mine.choice === "startAgain") {
      sending = undefined;
    }
    act(mine.choice);
  };

  const send = (input: InputBegan | undefined, choice: Choice) => {
    if (!isArmed(input)) {
      return;
    }
    const mine = { choice, press: nextPress(), isSent: false, stop: undefined as (() => void) | undefined };
    sending = mine;
    item = { ...item!, failure: undefined };
    mine.stop = after(JUDGE_WAIT, () => judged(mine, false, "no word of the compositor on it in time"));
    publish();
    if (!say({ question: "answered", number: item.number, press: mine.press })) {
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
  watchLinked((app) => {
    // Done with it for as long as the service still lists it (`take`).
    over.add(app);
    if (item?.app === app && item.stage === "asking" && !sending?.isSent) {
      clear();
      next();
      publish();
    }
  });
  watchWindows((told) => {
    const was = view?.isOpen;
    windows = told;
    if (closing && told && !told.get(closing.app)) {
      const { app, stop } = closing;
      closing = undefined;
      stop();
      start(app);
    }
    if (view?.stage === "linked" && was !== (told?.get(view.app) ?? 0) > 0) {
      restartWait();
      publish();
    }
  });
  watchQuit((word, app) => {
    if (closing && word !== "pressed" && (app === undefined || app === closing.app)) {
      closing.stop();
      closing = undefined;
      log(`[links] an app stays open, and is not started again: ${word}`);
    }
  });
  service.watchRequests(take);

  return {
    isTaken: () => item !== undefined,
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
    choose: (environment, input) => {
      const chosen = item?.environments.find(({ id }) => id === environment);
      if (chosen && item!.stage === "asking" && isArmed(input)) {
        item = { ...item!, chosen };
        publish();
      }
    },
    link: (input) => item?.stage === "asking" && send(input, "link"),
    refuse: (input) => item?.stage === "asking" && send(input, "refuse"),
    close: (input) => send(input, "close"),
    startAgain: (input) => item?.stage === "linked" && send(input, "startAgain"),
  };
}
