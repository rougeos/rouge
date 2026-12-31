// How each app is, worked out from the two that know (kit/docs/proposals/app-states.md, "One place
// joins them"): the compositor, which has the windows, the answers and the launches, and the service
// manager, which has the starts and how they ended.
//
// The two come one after the other, in either order, so what was seen of a start is kept until it is
// over: whether a launch asked for it, and when it last had a window.
import type { AppKey, FocusedApp, ToldApp, ToldApps } from "@rouge-kit/shell-feed";
import type { AppEnd, AppRun, AppRuns } from "@rouge-kit/system";

//
// Types.
//

/** How an app is, for the person. */
export type AppCondition =
  | "open"
  | "opening"
  /** It has been opening for 10 s, and has a window that still waits for its content. */
  | "takingLong"
  | "notAnswering"
  /** It ended by a fault with a window on the screen; until its next start, or `dismiss`. */
  | "quitUnexpectedly"
  /** It was asked for, and was not started, or ended before it showed a window; as long. */
  | NotOpened;

/** For no reason known, or for one of the question at an app's first start (`UNANSWERED`). */
type NotOpened = "couldNotOpen" | "couldNotAsk" | "changedMeanwhile";

export interface AppState {
  /** Its own among the rows, the same as long as it is there. */
  readonly key: string;
  /** The app, by the unit it runs in; undefined for a program that is no app the system knows. */
  readonly appId: string | undefined;
  /** Of an entry of a package that has several: the package's id (`ToldApp.of`). */
  readonly of?: string | undefined;
  /** That program's number, else undefined. */
  readonly program: number | undefined;
  /** What the window in front of that program says of itself: to be shown, never trusted. */
  readonly claimed: FocusedApp | undefined;
  /** 0 for an app that goes on with no window. */
  readonly windows: number;
  readonly condition: AppCondition;
}

/** An app that the person opened and that ended with a fault before it showed a window, which is
 *  still to be said to them in a dialog (shell-questions, startFailFlow.ts). One for each app, the
 *  newest; gone with its mark. */
export interface FailedOpening {
  readonly appId: string;
  readonly start: string;
}

export interface AppStates {
  readonly states: readonly AppState[];
  /** The row whose window has the keyboard, by its `key`. */
  readonly focused: string | undefined;
  readonly failed: readonly FailedOpening[];
  /** The ends that the notices may say "quit unexpectedly" of: all but those that the dialog has, and
   *  those a launch may yet be told of. */
  readonly quits: readonly AppEnd[];
}

interface Joined extends AppStates {
  /** After how long a row changes though nobody says anything; undefined: none will. */
  readonly againInMs: number | undefined;
}

/** What was seen of a start that is not over. */
interface Seen {
  /** A launch waits for its window. */
  isAsked: boolean;
  hasWindow: boolean;
  lostWindowAt: number;
  /** A window of this start was shown at some time. */
  hadWindow: boolean;
  /** Since when it has run with nothing that held it back: a question of the system's is not its time. */
  runsSince: number;
  /** Its place among the starts as they were first seen: an earlier one was running before it. */
  readonly order: number;
}

/** How a start ended, where the person is told. */
interface Mark {
  readonly condition: "quitUnexpectedly" | NotOpened;
  /** Undefined: there was none. */
  readonly start: string | undefined;
  readonly at: number;
  /** The person is asked in a dialog (`FailedOpening`). */
  readonly isToAsk?: boolean;
}

/** What is made of an end. */
interface Verdict {
  /** No notice says it either: the app had closed its last window. */
  readonly isQuiet?: boolean;
  readonly mark: Mark["condition"] | undefined;
  readonly isToAsk: boolean;
  /** Nobody asked for it, as far as is told. */
  readonly isUnasked: boolean;
}

//
// Constants.
//

/** A launch with no start of its app this long after the press started nothing. */
const STARTS_WITHIN_MS = 2000;

/** The windows of an app that crashes are gone before its end is told: one that lost its last this
 *  shortly before had it on the screen. */
const JUST_LOST_MS = 2000;

/** For how long after its start an app that showed no window is still one that the person waits for.
 *  Long enough for a first start that takes minutes (shaders, a download) before it fails; past it, what
 *  ran was working out of sight, and a dialog about "opening" would be of something long forgotten. */
export const WAITED_FOR_MS = 10 * 60_000;

/** An end by a fault while a window of the app is still told waits this long for the compositor to say
 *  how that window went. */
const WINDOWS_TOLD_WITHIN_MS = 1000;

/** A launch may be told this long after the end of its start: until then an end with a fault that
 *  nobody asked for is not yet given to the notices. */
const TOLD_LATE_MS = 1000;

/** The exit statuses that the service manager gives a service whose program it could not begin (203: no
 *  such program). Nothing of the app ran, so it did not close; who asked for it is answered that it was
 *  not started (the launcher says so). */
const NEVER_RAN = (status: number): boolean => status >= 200 && status <= 243;

/** What `flatpak run` ends with where the question of an app's first start kept it closed
 *  (os/docs/flatpak-ceiling.md), and what the person is told. */
const UNANSWERED: ReadonlyMap<number, NotOpened | undefined> = new Map([
  // They closed the question themselves.
  [193, undefined],
  // No question came on the screen.
  [194, "couldNotAsk"],
  // The app was removed, updated or installed anew while the question stood.
  [195, "changedMeanwhile"],
]);

//
// Joining.
//

const hasWindows = (app: ToldApp | undefined): boolean => app !== undefined && app.windows > 0;

const keyOf = (key: AppKey): string => ("id" in key ? `app ${key.id}` : `program ${key.program}`);

/** Joins what is told from now on. `join` takes all of it, at each change of either: `runs` undefined
 *  while the service manager says nothing. `now` is on the clock of `ToldApp.opening`. */
export function appStatesJoiner(): {
  readonly join: (told: ToldApps, runs: AppRuns | undefined, now: number) => Joined;
  /** A press asked for the app, and the answer is that it was not started. */
  readonly notStarted: (appId: string, now: number) => void;
  /** Takes away how an app ended. */
  readonly dismiss: (appId: string) => void;
} {
  const seen = new Map<string, Seen>();
  /** The ends that were judged, each with the time by which a launch would still be of its start: the
   *  launch may be told after the end. `-Infinity` once it is settled. */
  const judged = new Map<string, number>();
  const marks = new Map<string, Mark>();
  /** The ends that the dialog has, and those of an app that had closed: no notice says them. */
  const asked = new Set<string>();
  /** The ends with a fault that nobody asked for, and since when they are held back from the notices. */
  const held = new Map<string, number>();
  /** The ends that wait for their windows to go (`WINDOWS_TOLD_WITHIN_MS`), and until when. */
  const waiting = new Map<string, number>();
  let orders = 0;
  /** The packages that were told with windows under their entries and none of their own. They stay
   *  without an icon until a window of their own comes, also between their last window and the program's end. */
  const onlyParts = new Set<string>();

  /** `app` is what is told under the start's own id, `box` under its sandbox's: a window of either is one
   *  of this start, as is one of its own process where the compositor names it by no app. */
  const look = (run: AppRun, app: ToldApp | undefined, box: ToldApp | undefined, programs: ToldApps["programs"], now: number) => {
    // (What the helper tells beside `AppRun`: kit/packages/system, sources.ts.)
    const { isWaiting } = run as AppRun & { readonly isWaiting?: boolean };
    const s = seen.get(run.start) ?? { isAsked: false, hasWindow: false, lostWindowAt: -Infinity, hadWindow: false, runsSince: now, order: (orders += 1) };
    seen.set(run.start, s);
    if (isWaiting) {
      s.runsSince = now;
    }
    // (A program's windows that say another app than its unit's are told apart, with the unit.)
    s.hadWindow ||= programs.some((p) => p.unit === run.id && p.windows > 0);
    if (hasWindows(app) || hasWindows(box)) {
      s.hasWindow = true;
      s.hadWindow = true;
      s.isAsked = false;
      return;
    }
    if (s.hasWindow) {
      s.hasWindow = false;
      s.lostWindowAt = now;
    }
    s.isAsked ||= app?.opening !== undefined;
  };

  /** What the person is told of an end. */
  const judge = (end: AppEnd, app: ToldApp | undefined, box: ToldApp | undefined, runs: AppRuns, closed: ReadonlySet<string>, before: number, now: number): Verdict => {
    const nothing = { mark: undefined, isToAsk: false, isUnasked: false };
    const s = seen.get(end.start);
    // Another copy that ran before this start: this one handed over to it, or was one too many. What came
    // after it is of this start itself (a sandbox's own unit). Another entry's start of the same sandboxed
    // app is such a copy where this one ended of itself; after a fault it is not.
    const isOlder = (run: AppRun) => run.start !== end.start && (seen.get(run.start)?.order ?? Infinity) <= (s?.order ?? before + 1) - 1;
    const isCopy = (run: AppRun) => run.id === end.id || (end.how === "exited" && end.sandbox !== undefined && run.sandbox === end.sandbox);
    if (runs.runs.some((run) => isCopy(run) && isOlder(run))) {
      return nothing;
    }
    const hadWindow = s === undefined ? hasWindows(app) || hasWindows(box) : s.hasWindow || now - s.lostWindowAt < JUST_LOST_MS;
    const isAsked = s === undefined ? app?.opening !== undefined : s.isAsked;
    // It closed, or did as it was asked to: how its program ends after that is no fault to tell of.
    // (Only for a start that had a window: the list may be of the one before.)
    if ((s?.hadWindow || hadWindow) && (closed.has(end.id) || (end.sandbox !== undefined && closed.has(end.sandbox)))) {
      return { ...nothing, isQuiet: true };
    }
    // One that had a window has opened: whatever was pressed since, it is not one that could not. A fault
    // long after its last window is the notices' alone.
    if (s?.hadWindow && !hadWindow) {
      return nothing;
    }
    if (hadWindow) {
      return { ...nothing, mark: end.how === "fault" ? "quitUnexpectedly" : undefined };
    }
    if (!isAsked) {
      return { ...nothing, isUnasked: true };
    }
    if (end.how === "exited" && (end.status === 0 || UNANSWERED.has(end.status))) {
      return { ...nothing, mark: UNANSWERED.get(end.status) };
    }
    if (end.how === "exited" && NEVER_RAN(end.status)) {
      return { ...nothing, mark: "couldNotOpen" };
    }
    const isToAsk = !s?.hadWindow && !hasWindows(app) && !hasWindows(box) && now - (s?.runsSince ?? now) <= WAITED_FOR_MS;
    return { mark: "couldNotOpen", isToAsk, isUnasked: false };
  };

  const join = (told: ToldApps, runs: AppRuns | undefined, now: number): Joined => {
    const byId = new Map(told.apps.map((app) => [app.id, app]));
    let againInMs: number | undefined;
    const quits: AppEnd[] = [];
    if (runs !== undefined) {
      const boxOf = ({ sandbox }: AppRun | AppEnd) => (sandbox === undefined ? undefined : byId.get(sandbox));
      const before = orders;
      const closed = new Set(told.closed);
      runs.runs.forEach((run) => look(run, byId.get(run.id), boxOf(run), told.programs, now));
      for (const end of runs.ends) {
        const app = byId.get(end.id);
        const askedBy = judged.get(end.start);
        if (askedBy !== undefined && !(app?.opening !== undefined && app.opening.since <= askedBy)) {
          continue;
        }
        // (Where another start of it goes on, the windows may well be that one's.)
        const isShared = runs.runs.some((run) => run.id === end.id || (end.sandbox !== undefined && run.sandbox === end.sandbox));
        if (end.how === "fault" && askedBy === undefined && !isShared && seen.get(end.start)?.hasWindow && (hasWindows(app) || hasWindows(boxOf(end)))) {
          const until = waiting.get(end.start) ?? now + WINDOWS_TOLD_WITHIN_MS;
          waiting.set(end.start, until);
          if (until > now) {
            againInMs = Math.min(againInMs ?? Infinity, until - now);
            continue;
          }
        }
        waiting.delete(end.start);
        const { mark, isToAsk, isUnasked, isQuiet } = judge(end, app, boxOf(end), runs, closed, before, now);
        judged.set(end.start, isUnasked ? now : -Infinity);
        if (mark !== undefined) {
          marks.set(end.id, { condition: mark, start: end.start, at: now, isToAsk });
        }
        // (Nor does a notice say "quit unexpectedly" of what never ran.)
        if (isQuiet || isToAsk || (mark === "couldNotOpen" && end.how === "exited" && NEVER_RAN(end.status))) {
          asked.add(end.start);
          held.delete(end.start);
        } else if (!isUnasked) {
          held.delete(end.start);
        } else if (!held.has(end.start) && end.how === "fault" && askedBy === undefined) {
          held.set(end.start, now + TOLD_LATE_MS);
        }
      }
      for (const end of runs.ends) {
        const until = held.get(end.start) ?? -Infinity;
        if (until > now) {
          againInMs = Math.min(againInMs ?? Infinity, until - now);
        } else if (end.how === "fault" && !asked.has(end.start) && !waiting.has(end.start)) {
          quits.push(end);
        }
      }
      const isOver = new Set(runs.ends.map((end) => end.start));
      const goesOn = new Set(runs.runs.map((run) => run.start));
      [...waiting.keys()].filter((start) => !isOver.has(start)).forEach((start) => waiting.delete(start));
      [...seen.keys()].filter((start) => !goesOn.has(start) && !waiting.has(start)).forEach((start) => seen.delete(start));
      [...judged.keys()].filter((start) => !isOver.has(start)).forEach((start) => judged.delete(start));
      [...held.keys()].filter((start) => !isOver.has(start)).forEach((start) => held.delete(start));
      [...asked].filter((start) => !isOver.has(start)).forEach((start) => asked.delete(start));
      const isPast = (id: string, { start }: Mark) => (start === undefined ? runs.runs.some((run) => run.id === id) : !isOver.has(start));
      [...marks].filter(([id, mark]) => isPast(id, mark)).forEach(([id]) => marks.delete(id));
    }

    // (A start of an entry is its package's program too.)
    const started = new Set(runs?.runs.flatMap((run) => [run.id, run.sandbox ?? run.id]));
    [...onlyParts].filter((id) => !byId.has(id)).forEach((id) => onlyParts.delete(id));
    const row = (app: ToldApp): readonly AppState[] => {
      const { id, answers, opening, ownWindows, of } = app;
      const windows = ownWindows ?? app.windows;
      if (windows > 0) {
        onlyParts.delete(id);
      } else if (ownWindows === 0) {
        onlyParts.add(id);
      }
      // Asked for once more, or open: what was said of an earlier end is over, however its start is
      // told. (Else it comes back as that window goes.)
      if (windows > 0 || (opening !== undefined && opening.since > (marks.get(id)?.at ?? Infinity))) {
        marks.delete(id);
      }
      const mark = marks.get(id);
      if (opening !== undefined && windows === 0 && mark === undefined && runs !== undefined && !started.has(id)) {
        const left = opening.since + STARTS_WITHIN_MS - now;
        if (left <= 0) {
          return [];
        }
        againInMs = Math.min(againInMs ?? Infinity, left);
      }
      // A package whose windows are all under its entries has no icon of its own. (One that is asked for
      // itself does, until the window comes.)
      if (onlyParts.has(id) && opening === undefined && mark === undefined) {
        return [];
      }
      const condition =
        !answers ? "notAnswering"
        : windows > 0 ? "open"
        : mark !== undefined ? mark.condition
        : opening === undefined ? "open"
        : opening.isLate ? "takingLong"
        : "opening";
      return [{ key: keyOf({ id }), appId: id, of, program: undefined, claimed: undefined, windows, condition }];
    };

    const apps = told.apps.flatMap(row);
    const ended = [...marks].filter(([id]) => !byId.has(id)).map(([id, mark]): AppState =>
      ({ key: keyOf({ id }), appId: id, program: undefined, claimed: undefined, windows: 0, condition: mark.condition }));
    const programs = told.programs.map(({ program, claimed, windows, answers }): AppState =>
      ({ key: keyOf({ program }), appId: undefined, program, claimed, windows, condition: answers ? "open" : "notAnswering" }));
    const failed = [...marks].flatMap(([appId, { isToAsk, start }]): FailedOpening[] => (isToAsk && start !== undefined ? [{ appId, start }] : []));
    return { states: [...apps, ...ended, ...programs], focused: told.focus && keyOf(told.focus), failed, quits, againInMs };
  };

  return {
    join,
    notStarted: (appId, now) => {
      // (The answer may come after the end of the same start was judged: that mark says more.)
      if (!marks.get(appId)?.isToAsk) {
        marks.set(appId, { condition: "couldNotOpen", start: undefined, at: now });
      }
    },
    dismiss: (appId) => marks.delete(appId),
  };
}
