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

export interface AppStates {
  readonly states: readonly AppState[];
  /** The row whose window has the keyboard, by its `key`. */
  readonly focused: string | undefined;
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
}

/** How a start ended, where the person is told. */
interface Mark {
  readonly condition: "quitUnexpectedly" | NotOpened;
  /** Undefined: there was none. */
  readonly start: string | undefined;
  readonly at: number;
}

//
// Constants.
//

/** A launch with no start of its app this long after the press started nothing. */
const STARTS_WITHIN_MS = 2000;

/** The windows of an app that crashes are gone before its end is told: one that lost its last this
 *  shortly before had it on the screen. */
const JUST_LOST_MS = 2000;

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
  /** The packages that were told with windows under their entries and none of their own. They stay
   *  without an icon until a window of their own comes, also between their last window and the program's end. */
  const onlyParts = new Set<string>();

  /** `app` is what is told under the start's own id, `box` under its sandbox's: a window of either is one
   *  of this start. */
  const look = (app: ToldApp | undefined, box: ToldApp | undefined, start: string, now: number) => {
    const s = seen.get(start) ?? { isAsked: false, hasWindow: false, lostWindowAt: -Infinity };
    seen.set(start, s);
    if (hasWindows(app) || hasWindows(box)) {
      s.hasWindow = true;
      s.isAsked = false;
      return;
    }
    if (s.hasWindow) {
      s.hasWindow = false;
      s.lostWindowAt = now;
    }
    s.isAsked ||= app?.opening !== undefined;
  };

  /** What the person is told of an end, if anything. */
  const judge = (end: AppEnd, app: ToldApp | undefined, box: ToldApp | undefined, runs: AppRuns, now: number): Mark["condition"] | "unasked" | undefined => {
    // Another copy runs: this one handed over to it, or was one too many. Another entry's start of the
    // same sandboxed app is such a copy where this one ended of itself; after a fault it is not.
    const isHandedOver = (run: AppRun) => run.id === end.id || (end.how === "exited" && end.sandbox !== undefined && run.sandbox === end.sandbox);
    if (runs.runs.some(isHandedOver)) {
      return undefined;
    }
    const s = seen.get(end.start);
    const hadWindow = s === undefined ? hasWindows(app) || hasWindows(box) : s.hasWindow || now - s.lostWindowAt < JUST_LOST_MS;
    const isAsked = s === undefined ? app?.opening !== undefined : s.isAsked;
    if (hadWindow) {
      return end.how === "fault" ? "quitUnexpectedly" : undefined;
    }
    if (!isAsked) {
      return "unasked";
    }
    return end.how === "exited" && UNANSWERED.has(end.status) ? UNANSWERED.get(end.status) : "couldNotOpen";
  };

  const join = (told: ToldApps, runs: AppRuns | undefined, now: number): Joined => {
    const byId = new Map(told.apps.map((app) => [app.id, app]));
    if (runs !== undefined) {
      const boxOf = ({ sandbox }: AppRun | AppEnd) => (sandbox === undefined ? undefined : byId.get(sandbox));
      runs.runs.forEach((run) => look(byId.get(run.id), boxOf(run), run.start, now));
      for (const end of runs.ends) {
        const app = byId.get(end.id);
        const askedBy = judged.get(end.start);
        if (askedBy !== undefined && !(app?.opening !== undefined && app.opening.since <= askedBy)) {
          continue;
        }
        const condition = judge(end, app, boxOf(end), runs, now);
        judged.set(end.start, condition === "unasked" ? now : -Infinity);
        if (condition !== undefined && condition !== "unasked") {
          marks.set(end.id, { condition, start: end.start, at: now });
        }
      }
      const isOver = new Set(runs.ends.map((end) => end.start));
      const goesOn = new Set(runs.runs.map((run) => run.start));
      [...seen.keys()].filter((start) => !goesOn.has(start)).forEach((start) => seen.delete(start));
      [...judged.keys()].filter((start) => !isOver.has(start)).forEach((start) => judged.delete(start));
      const isPast = (id: string, { start }: Mark) => (start === undefined ? runs.runs.some((run) => run.id === id) : !isOver.has(start));
      [...marks].filter(([id, mark]) => isPast(id, mark)).forEach(([id]) => marks.delete(id));
    }

    let againInMs: number | undefined;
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
      if (opening !== undefined && opening.since > (marks.get(id)?.at ?? Infinity)) {
        marks.delete(id); // asked for once more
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
    return { states: [...apps, ...ended, ...programs], focused: told.focus && keyOf(told.focus), againInMs };
  };

  return {
    join,
    notStarted: (appId, now) => marks.set(appId, { condition: "couldNotOpen", start: undefined, at: now }),
    dismiss: (appId) => marks.delete(appId),
  };
}
