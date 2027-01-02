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
// - An app that needs the computer's commands and is not linked is asked about in the same way (D585),
//   with the link dialog's card. For `link` the environments are watched while it stands, and it is seen
//   once they are known. "Link" is the one yes: the link is made first, and the question is answered once
//   that says done. Every environment is offered, a ready one first. For one whose image is not there the
//   card says so, and once linked its download is started. A card that comes to say something else drops
//   a press that is not judged yet; a download's progress is not part of it. With no environment, the card
//   says so and leads to Settings, which closes the question, as "Don't Open" does. `no_dev_mode` can only be closed, or lead to Settings' Account
//   page in the same way. Nothing of the two is kept as a no: the next start asks again.
import { IN_SIGHT } from "@rouge-kit/components/in-sight";
import type { PermissionEnd, PermissionQuestion, PermissionQuestions } from "@rouge-kit/system";
import type { DevelopmentEnvironment, Environment, EnvironmentChange, LinkChange, SetupFailure } from "@rouge-kit/system/environments";
import type { Press } from "@rouge-kit/apps";
import type { InputBegan } from "@rouge-kit/react/platform";
import type { QuestionFeed, QuestionLine, WaitingPlace } from "@rouge-kit/shell-feed";
import { filesSaid, folderWord } from "./folderChoice.ts";
import type { LinkFailure } from "./linkFlow.ts";
import { nextPress } from "./pressNumber.ts";
import { pressRefusal } from "./pressRefusal.ts";

//
// Types.
//

export interface LinkDownload {
  readonly state: "waiting" | "fetching" | "failed";
  /** Why the last one did not finish, with `failed`. */
  readonly reason?: SetupFailure;
  /** The connection is one where data costs money or is counted. */
  readonly isMetered: boolean;
}

/** What the card of a `link` question offers. */
export interface AskedLink {
  /** `needed`: there is an environment to link to. */
  readonly stage: "needed" | "noEnvironment";
  readonly environments: readonly Environment[];
  /** The one that "Link" takes. */
  readonly chosen: Environment | undefined;
  readonly failure: LinkFailure | undefined;
  /** Of the chosen one, while its image is not there: what the card says of it. No bytes are here, so
   *  that a download's progress changes nothing of the card. */
  readonly download?: LinkDownload;
}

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
  /** Only for a `link` question. */
  readonly link?: AskedLink;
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
  /** Open, Done or Link: what the card says. */
  readonly answer: (input: InputBegan | undefined) => void;
  /** `link`: the environment that "Link" will take. */
  readonly choose: (environment: string, input: InputBegan | undefined) => void;
  /** `link` with no environment, or `no_dev_mode`: Settings, and the question is closed.
   *  `press` is what Settings is opened with, taken as the person pressed. */
  readonly showSettings: (input: InputBegan | undefined, press: Press) => void;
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
  /** For a `link` question, while it stands: the environments there are, once they are known and at
   *  each change. Returns the end of the watch. */
  readonly watchEnvironments: (listener: (environments: readonly DevelopmentEnvironment[]) => void) => () => void;
  readonly link: (app: string, environment: string) => Promise<LinkChange>;
  /** Starts the download of an environment's image, on any connection, and returns at once. */
  readonly fetch: (environment: string) => Promise<EnvironmentChange>;
  /** For a `link` question, while it stands: whether the connection is metered, once that is known and
   *  at each change. Returns the end of the watch. */
  readonly watchMetered: (listener: (isMetered: boolean) => void) => () => void;
  /** A link was made here. */
  readonly linked: (app: string) => void;
  readonly openSettings: (page: "environments" | "account", press: Press) => void;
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

/** Every switch that a question can have, and where it starts: a folder's starts as its `files` row does. */
const switchesOf = (permissions: PermissionQuestion["permissions"]) => permissions.filter((p) => DRAWN_WORDS.includes(p.word)).flatMap(({ word, isOn, folders }) => [
  { word, isOn },
  ...(Array.isArray(folders) ? folders.map(({ name }) => ({ word: folderWord(name), isOn })) : []),
]);

/** What the service is told, from the switches as the card shows them. A word with no row is a no. */
function answersOf({ kind, permissions }: PermissionQuestion, allowed: ReadonlySet<string>, isYes: boolean): Parameters<PermissionQuestions["answer"]>[1] {
  return permissions.filter((p) => DRAWN_WORDS.includes(p.word)).map((p) =>
    p.word === "files" ? filesSaid(p, allowed, isYes) : { word: p.word, isYes: isYes && (kind === "alone" || allowed.has(p.word)) });
}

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
  let sending: {
    readonly number: string; readonly isStart: boolean; readonly isYes: boolean; readonly isKept: boolean; readonly press: number;
    /** The question and the switches as the card showed them when it was pressed: the answer is
     *  made from these, whatever stands when the compositor's word comes. */
    readonly id: string; readonly kind: PermissionQuestion["kind"]; readonly answers: Parameters<PermissionQuestions["answer"]>[1];
    /** What is linked before the answer is said. */
    readonly environment?: string;
    /** The card said that the environment's image is not there yet. */
    readonly isDownloadNeeded?: boolean;
    /** Opened once the press counts. */
    readonly settings?: Press;
    isSent: boolean; isLinked?: boolean; isUpSaid: boolean; stop?: () => void;
  } | undefined;
  /** A `link` question's: the environments as last read, the one that the person chose, those that a
   *  link found gone, and why the last "Link" changed nothing. */
  let listed: readonly DevelopmentEnvironment[] | undefined;
  let chosen: string | undefined;
  const removed = new Set<string>();
  let isMetered = false;
  let linkFailure: LinkFailure | undefined;
  let unwatch: (() => void) | undefined;
  /** Lines of an end that could not be written yet. */
  let owed: QuestionLine[] = [];
  /** Whether the question had the keyboard as it came to be seen. */
  let cameAsked: boolean | undefined;
  let reached = 0;
  let view: QuestionView | undefined;
  let feed: QuestionFeed | undefined;

  const isSeen = () => question !== undefined && !isHidden && feed?.mayShow === true && feed.up === question.number
    && (question.kind !== "link" || listed !== undefined);

  const askedLink = (): AskedLink | undefined => {
    if (question?.kind !== "link" || !listed) {
      return undefined;
    }
    const left = listed.filter(({ id }) => !removed.has(id));
    const environments = left.map(({ id, name, color }) => ({ id, name, ...(color && { color }) }));
    // The one that the person chose, and at first one that is there.
    const picked = left.find(({ id }) => id === chosen) ?? left.find(({ setup }) => setup.kind === "ready") ?? left[0];
    const setup = picked?.setup;
    const download = setup && setup.kind !== "ready"
      ? { state: setup.kind, ...(setup.kind === "failed" && { reason: setup.reason }), isMetered: isMetered || (setup.kind === "waiting" && setup.isMetered === true) }
      : undefined;
    return { stage: picked ? "needed" : "noEnvironment", environments, chosen: environments.find(({ id }) => id === picked?.id), download, failure: linkFailure };
  };

  /** What the card is drawn from has changed: a card that says something else is armed anew. */
  const seeAnew = (change: () => void) => {
    const was = askedLink();
    const said = (card: AskedLink | undefined) => JSON.stringify([card?.stage, card?.environments, card?.chosen, card?.download]);
    change();
    const now = askedLink();
    // The one that is chosen stays chosen.
    chosen = now?.chosen?.id ?? chosen;
    if (said(was) !== said(now)) {
      dropUnjudged();
      startAgain();
      publish();
    }
  };

  const seeEnvironments = (environments: readonly DevelopmentEnvironment[]) => seeAnew(() => (listed = environments));
  const seeMetered = (is: boolean) => seeAnew(() => (isMetered = is));

  /** A press belongs to what was on the card when it was made: one the compositor has not judged
   *  yet is dropped when that changes, and the service is told nothing of it. */
  const dropUnjudged = () => {
    if (sending && !sending.isSent) {
      sending.stop?.();
      sending = undefined;
    }
  };

  const startAgain = () => {
    stopWaiting();
    drawing += 1;
    isDrawn = false;
    isWaited = false;
  };

  const publish = () => {
    const isAsked = feed?.isAsked === true && question?.kind !== "alone";
    const isLinking = question?.kind === "link" || question?.kind === "no_dev_mode";
    cameAsked = isSeen() ? (cameAsked ?? isAsked) : undefined;
    reached = isSeen() ? reached : 0;
    view = isSeen()
      ? {
          question: question!,
          isAsked,
          isSaid: !cameAsked,
          reached,
          isDefault: isAsked && !isLinking && question!.maker !== "not_confirmed" && question!.risks.length === 0,
          allowed,
          isFailed,
          link: askedLink(),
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
    unwatch?.();
    unwatch = undefined;
    listed = undefined;
    chosen = undefined;
    removed.clear();
    isMetered = false;
    linkFailure = undefined;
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
    dropUnjudged();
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
      allowed = new Set(switchesOf(kept.permissions).filter((s) => s.isOn).map((s) => s.word));
      startAgain();
    } else if (asks(kept) !== asks(question)) {
      // A switch that was there stays as the person left it.
      const before = new Set(switchesOf(question.permissions).map((s) => s.word));
      allowed = new Set(switchesOf(kept.permissions).filter((s) => (before.has(s.word) ? allowed.has(s.word) : s.isOn)).map((s) => s.word));
      dropUnjudged();
      startAgain();
    } else if (isHidden) {
      startAgain();
    }
    const isNew = !question;
    isHidden = false;
    question = kept;
    if (isNew && kept.kind === "link") {
      const ends = [around.watchEnvironments(seeEnvironments), around.watchMetered(seeMetered)];
      unwatch = () => ends.forEach((end) => end());
    }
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
    // Once the link is made the start goes on, whatever became of the answer.
    const { number, isYes, isLinked = false } = sending;
    if (end.kind === "done" || end.kind === "gone") {
      if (question?.number === number) {
        sending.isUpSaid = isUpSaid;
      }
      settle(end.kind === "done" || isLinked);
    } else {
      log(`[questions] the ${isYes ? "answer" : "close"} did not go through: ${end.kind === "notDone" ? end.reason : "not known"}`);
      if (question?.number === number) {
        sending = undefined;
        isFailed = true;
      } else {
        settle(isLinked);
      }
    }
    sayUp();
    publish();
  };

  const notLinked = (of: object, environment: string, result: Exclude<LinkChange, { readonly kind: "done" }>) => {
    if (sending !== of) {
      return;
    }
    const reason = result.kind === "notKnown" ? "not known" : result.reason;
    log(`[questions] the link did not go through: ${reason}`);
    if (question?.number !== sending.number) {
      settle(false);
      sayUp();
      return publish();
    }
    sending = undefined;
    if (reason === "noEnvironment") {
      removed.add(environment);
      linkFailure = "noEnvironment";
    } else {
      linkFailure = result.kind === "notKnown" ? "notKnown" : reason === "failed" || reason === "noService" || reason === "notSent" ? "notSaved" : "notLinked";
    }
    startAgain();
    publish();
  };

  /** The link, and once that says done the answer. */
  const linkAndAnswer = async (mine: NonNullable<typeof sending>, app: string, environment: string) => {
    const result = await around.link(app, environment);
    if (result.kind !== "done") {
      return notLinked(mine, environment, result);
    }
    mine.isLinked = true;
    around.linked(app);
    // A download that an app's command starts is not shown in the list: it is started here, so that it
    // is seen, and not waited for. The link stands whatever becomes of it.
    if (mine.isDownloadNeeded) {
      void around.fetch(environment).then((result) => {
        if (result.kind !== "done") {
          log(`[questions] the download was not started: ${result.kind === "notKnown" ? "not known" : result.reason}`);
        }
      });
    }
    ended(mine, await service.answer(mine.number, []));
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
    const { id, kind, answers } = mine;
    if (mine.settings) {
      around.openSettings(kind === "no_dev_mode" ? "account" : "environments", mine.settings);
    }
    const sent = !mine.isKept
      ? service.close(mine.number)
      : mine.environment !== undefined
        ? undefined
        : service.answer(mine.number, answers);
    publish();
    if (sent) {
      void sent.then((end) => ended(mine, end));
    } else {
      void linkAndAnswer(mine, id, mine.environment!);
    }
  };

  const send = (input: InputBegan | undefined, isYes: boolean, isKept: boolean, more: { readonly environment?: string; readonly isDownloadNeeded?: boolean; readonly settings?: Press } = {}) => {
    if (!isArmed(input)) {
      return;
    }
    const { number, id, kind } = question!;
    // Taken here, at the press.
    const answers = answersOf(question!, allowed, isYes);
    const mine: NonNullable<typeof sending> = { number, id, kind, answers, isStart: kind !== "alone", isYes, isKept, ...more, press: nextPress(), isSent: false, isUpSaid: false };
    sending = mine;
    isFailed = false;
    linkFailure = undefined;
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
    choose: (environment, input) => {
      if (askedLink()?.environments.some(({ id }) => id === environment) && isArmed(input)) {
        chosen = environment;
        publish();
      }
    },
    answer: (input) => {
      if (question?.kind === "link") {
        const link = askedLink();
        const environment = link?.chosen?.id;
        if (environment !== undefined) {
          send(input, true, true, { environment, isDownloadNeeded: link?.download !== undefined });
        }
      } else if (question?.kind !== "no_dev_mode") {
        send(input, true, true);
      }
    },
    showSettings: (input, press) => {
      if (question?.kind === "no_dev_mode" || askedLink()?.stage === "noEnvironment") {
        send(input, false, false, { settings: press });
      }
    },
    // Don't Allow is a no that is kept; Don't Open and Not Now keep nothing.
    refuse: (input) => send(input, false, question?.kind === "alone"),
    close: (input) => send(input, false, false),
  };
}

/** What the card asks and tells: all of the question but the token, which is not drawn. */
function asks({ token, ...rest }: PermissionQuestion): string {
  return JSON.stringify(rest);
}
