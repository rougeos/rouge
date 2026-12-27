// The apps' notices, fetched from the portal's receiver for as long as the desktop runs
// (desktop/portal/docs/notifications.md, section 2).
//
// One call is open all the time, so nothing polls. What it brings is stored first, and the next call
// says so: what the desktop had not stored when it ended comes again. How far that is, is stored with
// it, so the first call after a start says it too, and nothing is shown twice. Where nobody answers, or with
// what is no answer, it is asked again after a second, then less and less often, up to every half
// minute.
//
// What cannot be stored comes again too. After the second failure each is stored by itself, and one that
// cannot be is left out: it would hold up all that come after it.
import type { AppNoticeEntry, AppNoticesTaken, StoredNotices } from "@rouge-kit/system";
import type { Notices } from "./rules.ts";

//
// Types.
//

export interface AppNoticesOptions {
  readonly take: (stored?: StoredNotices) => Promise<AppNoticesTaken>;
  /** The last that was stored, by a run of the desktop before this one. */
  readonly stored: StoredNotices | undefined;
  /** Stores them, and `last` in the same write where it is given. False where they cannot be judged now, as
   *  while the installed apps are not known. Where it throws, none of them is stored. */
  readonly store: (entries: readonly AppNoticeEntry[], last?: StoredNotices) => boolean;
  readonly pause: (ms: number) => Promise<void>;
  readonly log: (line: string) => void;
}

export interface AppsOptions extends Pick<AppNoticesOptions, "take" | "log"> {
  readonly notices: Pick<Notices, "fromApps" | "installed" | "storedOfApps">;
  /** The apps installed, by a list that is whole; undefined while there is none. */
  readonly installed: () => Pick<ReadonlySet<string>, "has"> | undefined;
  /** Calls `read` each time that `installed` may say something else. */
  readonly watchInstalled: (read: () => void) => void;
  /** `setTimeout`, and what calls it off. */
  readonly later: (run: () => void, ms: number) => () => void;
}

//
// Constants.
//

const FIRST_PAUSE_MS = 1000;
const LAST_PAUSE_MS = 30_000;
/** After how long without a whole list of apps the log says why no app's notice comes. */
const SAID_AFTER_MS = 30_000;

//
// The call.
//

/** Stores each by itself, and says how many could not be. That all came is stored last and alone: where
 *  not even that can be, it is not the fault of one of them, and all come again. */
function storeEach({ store, log }: AppNoticesOptions, entries: readonly AppNoticeEntry[], last: StoredNotices): boolean {
  let leftOut = 0;
  for (const entry of entries) {
    try {
      store([entry]);
    } catch {
      leftOut += 1;
    }
  }
  const isStored = store([], last);
  if (isStored && leftOut > 0) {
    log(`[notices] ${leftOut} of the apps' notices could not be stored and are left out`);
  }
  return isStored;
}

export async function followAppNotices(options: AppNoticesOptions): Promise<never> {
  const { take, store, pause, log } = options;
  let { stored } = options;
  let pauseMs = FIRST_PAUSE_MS;
  let lastReason: string | undefined;
  let failures = 0;
  for (;;) {
    const answer = await take(stored);
    let reason: string;
    if (answer.kind === "taken") {
      const { entries, last } = answer;
      try {
        if (failures < 2 ? store(entries, last) : storeEach(options, entries, last)) {
          stored = last;
          pauseMs = FIRST_PAUSE_MS;
          lastReason = undefined;
          failures = 0;
          continue;
        }
        reason = "the installed apps are not known";
      } catch (error) {
        failures += 1;
        // Its name and SQLite's number alone: what an error says may hold a notice's words.
        const { name = "unknown", errcode = "" } = Object(error) as { name?: string; errcode?: number };
        reason = `they could not be stored: ${name} ${errcode}`.trimEnd();
      }
    } else {
      reason = answer.reason;
    }
    if (reason !== lastReason) {
      log(`[notices] the apps' notices do not come (${reason}); asked for again`);
      lastReason = reason;
    }
    await pause(pauseMs);
    pauseMs = Math.min(LAST_PAUSE_MS, pauseMs * 2);
  }
}

/** The apps' notices, of installed apps alone: none is asked for before all of those are known. */
export function followApps({ notices, installed, watchInstalled, take, later, log }: AppsOptions): void {
  let isAsked = false;
  const callOff = later(() => log("[notices] the apps' notices are not asked for yet: the list of installed apps is not whole"), SAID_AFTER_MS);
  const read = () => {
    const all = installed();
    if (!all) {
      return;
    }
    notices.installed(id => all.has(id));
    if (isAsked) {
      return;
    }
    isAsked = true;
    callOff();
    void followAppNotices({
      take,
      stored: notices.storedOfApps(),
      store: (entries, last) => {
        const now = installed();
        if (now) {
          notices.fromApps(entries, last, id => now.has(id));
        }
        return now !== undefined;
      },
      pause: ms => new Promise(resolve => void later(resolve, ms)),
      log,
    });
  };
  watchInstalled(read);
  read();
}
