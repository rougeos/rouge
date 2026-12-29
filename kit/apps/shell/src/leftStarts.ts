// Which starts of apps are left: they had a window, and now have none and no icon in the bar, so that
// nothing says that they run (T486; specs/32-memory-and-lifecycle.md, section 3.1). An app may go on without
// a window "but only if it shows a status icon" (the owner, D173).
//
// - Only what runs in Flatpak's sandbox is judged: the system's own apps go on unseen (D85).
// - A window counts wherever it is: on another desktop, covered, or of any app's other start. So does one that
//   is on its way.
// - One that never had a window here is not left: whose those are is still open (Q200). An app that lost its
//   last window before this began is such a one too.
// - Nothing is judged by what is not known. While one of the three says nothing, no time counts.
import type { ToldApp, ToldApps } from "@rouge-kit/shell-feed";
import type { AppRun, AppRuns, StatusIcons } from "@rouge-kit/system";

//
// Types.
//

/** Each undefined while the one that knows says nothing. */
export interface LeftSeen {
  readonly told: ToldApps | undefined;
  readonly runs: AppRuns | undefined;
  readonly icons: StatusIcons | undefined;
}

export interface Unseen {
  readonly run: AppRun;
  /** Since when it has had neither a window nor an icon. */
  readonly since: number;
  readonly isLeft: boolean;
}

interface Found {
  /** All three say something. */
  readonly isKnown: boolean;
  readonly unseen: readonly Unseen[];
  /** After how long another is left though nobody says anything; undefined: none will be. */
  readonly againInMs: number | undefined;
}

//
// Constants.
//

/** So long an app has to show another window, or an icon. */
const GRACE_MS = 10_000;

/** So long a window that was made and has not shown yet is on its way: as long as the compositor waits for one
 *  of the last session's. */
const ON_ITS_WAY_MS = 60_000;

//
// Finding.
//

/** `now` is on the clock of `ToldApp.opening`. To be called at each change of what is seen, and once more
 *  after `againInMs`. */
export function leftStartsFinder(): (seen: LeftSeen, now: number) => Found {
  const hadWindow = new Set<string>();
  const since = new Map<string, number>();

  return ({ told, runs, icons }, now) => {
    if (runs !== undefined) {
      const goesOn = new Set(runs.runs.map((run) => run.start));
      [...hadWindow].filter((start) => !goesOn.has(start)).forEach((start) => hadWindow.delete(start));
      [...since.keys()].filter((start) => !goesOn.has(start)).forEach((start) => since.delete(start));
    }
    const byId = new Map(told?.apps.map((app) => [app.id, app]));
    const judged = (runs?.runs ?? []).filter((run) => run.isSandboxed);
    // A start of one entry of a package is one program with the others': its package's row, under the
    // start's sandbox, counts the windows of all of them.
    const rowsOf = ({ id, sandbox }: AppRun) => [byId.get(id), sandbox === undefined ? undefined : byId.get(sandbox)];
    judged.filter((run) => rowsOf(run).some((app) => (app?.windows ?? 0) > 0)).forEach((run) => hadWindow.add(run.start));
    if (told === undefined || runs === undefined || icons === undefined || !icons.isWhole) {
      since.clear();
      return { isKnown: false, unseen: [], againInMs: undefined };
    }

    const withIcon = new Set(icons.icons.filter((icon) => icon.state !== "passive").map((icon) => icon.appId));
    let againInMs: number | undefined;
    const isOnItsWay = ({ opening, waitingSince }: ToldApp) => {
      const left = waitingSince === undefined ? 0 : waitingSince + ON_ITS_WAY_MS - now;
      if (left > 0) {
        againInMs = Math.min(againInMs ?? Infinity, left);
      }
      return opening !== undefined || left > 0;
    };
    const isSeen = (app: ToldApp | undefined) => app !== undefined && (app.windows > 0 || isOnItsWay(app));

    const unseen = judged.flatMap((run): Unseen[] => {
      if (run.state === "ending" || !hadWindow.has(run.start) || withIcon.has(run.id) || withIcon.has(run.sandbox ?? run.id) || rowsOf(run).some(isSeen)) {
        since.delete(run.start);
        return [];
      }
      const from = since.get(run.start) ?? now;
      since.set(run.start, from);
      const left = from + GRACE_MS - now;
      if (left > 0) {
        againInMs = Math.min(againInMs ?? Infinity, left);
      }
      return [{ run, since: from, isLeft: left <= 0 }];
    });
    return { isKnown: true, unseen, againInMs };
  };
}
