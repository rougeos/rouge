// The apps' notices, fetched from the portal's receiver for as long as the desktop runs
// (desktop/portal/docs/notifications.md, section 2).
//
// One call is open all the time, so nothing polls. What it brings is stored first, and the next call
// says so: what the desktop had not stored when it ended comes again. How far that is, is stored with
// it, so the first call after a start says it too, and nothing is shown twice. Where nobody answers, or with
// what is no answer, it is asked again after a second, then less and less often, up to every half
// minute.
import type { AppNoticeEntry, AppNoticesTaken, StoredNotices } from "@rouge-kit/system";

//
// Types.
//

export interface AppNoticesOptions {
  readonly take: (stored?: StoredNotices) => Promise<AppNoticesTaken>;
  /** The last that was stored, by a run of the desktop before this one. */
  readonly stored: StoredNotices | undefined;
  /** Stores them, and `last` in the same write; false where they cannot be judged now, as while the
   *  installed apps are not known. */
  readonly store: (entries: readonly AppNoticeEntry[], last: StoredNotices) => boolean;
  readonly pause: (ms: number) => Promise<void>;
  readonly log: (line: string) => void;
}

//
// Constants.
//

const FIRST_PAUSE_MS = 1000;
const LAST_PAUSE_MS = 30_000;

//
// The call.
//

export async function followAppNotices({ take, stored: storedBefore, store, pause, log }: AppNoticesOptions): Promise<never> {
  let stored = storedBefore;
  let pauseMs = FIRST_PAUSE_MS;
  let lastReason: string | undefined;
  for (;;) {
    const answer = await take(stored);
    if (answer.kind === "taken" && store(answer.entries, answer.last)) {
      stored = answer.last;
      pauseMs = FIRST_PAUSE_MS;
      lastReason = undefined;
      continue;
    }
    const reason = answer.kind === "taken" ? "the installed apps are not known" : answer.reason;
    if (reason !== lastReason) {
      log(`[notices] the apps' notices do not come (${reason}); asked for again`);
      lastReason = reason;
    }
    await pause(pauseMs);
    pauseMs = Math.min(LAST_PAUSE_MS, pauseMs * 2);
  }
}
