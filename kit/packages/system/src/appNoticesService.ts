// The notifications of apps, as the desktop's program fetches them (T1832): from `rouge-portal-notices`,
// which takes them from the portal and asks the person's answers about each app
// (desktop/portal/docs/notifications.md, section 2). For the desktop's one program: the notices go to
// whoever asks, once.
//
// One call is open all the time. It is answered when there is something, and says what was stored of
// the answers before, which the program then lets go of.
import { callService, type ServiceMethod } from "./serviceCall.ts";
import { countOf, fieldsOf, listOf, textOf, truthOf } from "./serviceRead.ts";

export interface AppNotice {
  /** One line, at most 200 characters; empty where the app gave none. */
  readonly title: string;
  /** At most 2,000 characters; empty where the app gave none. Never both. */
  readonly body: string;
  /** Milliseconds since the epoch. */
  readonly posted: number;
  /** The app asks that it is kept nowhere: a banner, and gone with it. */
  readonly isTransient: boolean;
  /** The app asks for no banner. */
  readonly isQuiet: boolean;
}

/** One is told from another by `app` and `id`: a second one of both takes the first one's place. */
export interface AppNoticeEntry {
  readonly app: string;
  /** The app's own id for it. */
  readonly id: string;
  /** `undefined`: the app took it back. */
  readonly notice: AppNotice | undefined;
}

/** The last notice that was stored: its number, of which run of the program. */
export interface StoredNotices {
  readonly run: string;
  readonly stored: number;
}

export type AppNoticesTaken =
  /** At least one, the oldest first. Once they are stored, give `last` with the next call. */
  | { readonly kind: "taken"; readonly entries: readonly AppNoticeEntry[]; readonly last: StoredNotices }
  /** Ask again after a pause. `reason` is a word for a log, not for the person. */
  | { readonly kind: "notTaken"; readonly reason: string };

/** The answer comes with the next notice, which may be in days: the longest that a timer can wait. */
const LONGEST_MS = 2 ** 31 - 1;

const take: ServiceMethod<Partial<StoredNotices>, Extract<AppNoticesTaken, { kind: "taken" }>> = {
  service: { interface: "com.rougeos.AppNotices", socket: { perPerson: "rouge-portal/notices" } },
  method: "Take",
  read: readTaken,
  timeoutMs: LONGEST_MS,
};

/** Waits for the next notices. `stored` is the last answer's `last`, once all of it is stored: what is
 *  not said to be stored comes again. */
export async function takeAppNotices(stored?: StoredNotices): Promise<AppNoticesTaken> {
  const result = await callService(take, stored ?? {});
  switch (result.kind) {
    case "done": return result.value;
    case "failed": return { kind: "notTaken", reason: result.error };
    default: return { kind: "notTaken", reason: result.reason };
  }
}

function readTaken(answer: unknown): Extract<AppNoticesTaken, { kind: "taken" }> {
  const o = fieldsOf(answer);
  const entries = listOf(o.entries, fieldsOf);
  const last = entries.at(-1);
  // It answers when there is something. None at all would have it asked again without end.
  if (last === undefined) throw new Error("nothing given");
  return { kind: "taken", entries: entries.map(readEntry), last: { run: textOf(o.run), stored: countOf(last.number) } };
}

function readEntry({ app, id, notice }: Record<string, unknown>): AppNoticeEntry {
  return { app: textOf(app), id: textOf(id), notice: notice === undefined ? undefined : readNotice(notice) };
}

function readNotice(notice: unknown): AppNotice {
  const o = fieldsOf(notice);
  return {
    title: textOf(o.title), body: textOf(o.body), posted: countOf(o.posted), isTransient: truthOf(o.is_transient), isQuiet: truthOf(o.is_quiet),
  };
}
