// What the desktop says by itself, and by which rules (T1781;
// kit/docs/proposals/notifications-and-controls.md, sections 6 and 8), with no screen.
//
// The four sources: an app's end by a fault, what the account service says to the session, the
// disk's space and the battery. There is one notice of a kind at a time, for faults one an app.
// - A thing that happens (an app's end) is a new notice; again, it replaces the one there is, and
//   has a banner of its own only if that one was seen.
// - A thing that lasts (little space, a low battery) is told once when it begins: its notice goes
//   when its cause has gone, and one that the person cleared does not come back while it lasts.
//   What was told is kept, so that a start of the program tells nothing twice. A source that
//   cannot say changes nothing.
import type { AppEnd, Battery, SessionNotices, StorageReport } from "@rouge-kit/system";
import type { Row, Store } from "./store.ts";

//
// Types.
//

export type NoticeKind = "appQuit" | "changesLost" | "spaceLow" | "spaceOut" | "battery";

/** A row of the table `notices`. An app's notice (a later step) has no kind, and its words. */
export type NoticeRow = Row & {
  readonly id: number;
  readonly kind: NoticeKind | null;
  /** The app it is about or from; empty for the desktop's own. */
  readonly app: string;
  readonly appKey: string;
  /** The values its words are made of, as JSON (`NoticeData`). */
  readonly data: string;
  /** Milliseconds since the epoch. */
  readonly posted: number;
  readonly isSeen: 0 | 1;
};

export interface NoticeData {
  /** Of little space: the bytes that can still be written. */
  readonly bytes?: number;
  /** Of the battery: its charge, 0 to 100. */
  readonly percent?: number;
}

export interface Notices {
  /** The ends the service manager knows of, and which ids are installed apps (undefined while
   *  that is not known). */
  readonly runs: (ends: readonly AppEnd[], isInstalled: ((id: string) => boolean) | undefined) => void;
  readonly session: (said: SessionNotices) => void;
  readonly storage: (report: StorageReport) => void;
  readonly battery: (battery: Battery) => void;
  readonly setLocked: (isLocked: boolean) => void;
  readonly setColumnOpen: (isOpen: boolean) => void;
  readonly setDoNotDisturb: (isOn: boolean) => void;
  readonly isDoNotDisturb: () => boolean;
  /** The person cleared these, or pressed one. */
  readonly clear: (ids: readonly number[]) => void;
  /** A banner's time is over, or it was closed: the notice stays in the column. */
  readonly expire: (id: number) => void;
  /** The ids that have a banner now, the newest first. */
  readonly banners: () => readonly number[];
  readonly subscribe: (listener: () => void) => () => void;
}

//
// Constants.
//

/** These stay until answered and show through Do Not Disturb. By the kind alone: no row, message
 *  or app can make a notice one of them. */
export const CRITICAL: ReadonlySet<NoticeKind | null> = new Set<NoticeKind>(["changesLost", "spaceOut", "battery"]);

/** How long a notice is kept (the owner's question on T1599 is open: written here alone). */
export const KEPT_MS = 7 * 24 * 60 * 60_000;
export const KEPT_AN_APP = 50;
export const KEPT_IN_ALL = 500;
export const BANNERS_AT_ONCE = 3;

const GIB = 1024 ** 3;
const MIB = 1024 ** 2;
/** Space is free again only this much above where it was called little, so that a disk at the
 *  line does not tell it over and over. */
const SPACE_BACK = 1.1;

//
// Reading.
//

/** The notices as the column lists them: by the app where there is one, else each kind alone, the
 *  newest first in a group, and the group with the newest first. */
export function groupsOf<R extends Pick<NoticeRow, "id" | "kind" | "app" | "posted">>(rows: readonly R[]): R[][] {
  const groups = new Map<string, R[]>();
  for (const row of [...rows].sort((a, b) => b.posted - a.posted || b.id - a.id)) {
    const key = row.app || `${row.kind}`;
    groups.set(key, [...(groups.get(key) ?? []), row]);
  }
  return [...groups.values()];
}

export function dataOf(row: NoticeRow): NoticeData {
  try {
    return (JSON.parse(row.data) ?? {}) as NoticeData;
  } catch {
    return {};
  }
}

//
// The rules.
//

export function createNotices(store: Store, now: () => number): Notices {
  const listeners = new Set<() => void>();
  let banners: readonly number[] = [];
  // The critical notices whose banner the lock took or held back: it comes once the screen is open.
  let waiting: readonly number[] = [];
  let isLocked = false;
  let isColumnOpen = false;

  const rows = () => store.all<NoticeRow>("notices");
  const find = (kind: NoticeKind, app: string) => rows().find(row => row.kind === kind && row.app === app);
  const doNotDisturb = () => store.get("settings", "doNotDisturb") !== undefined;

  const show = (next: readonly number[]) => {
    if (next.length !== banners.length || next.some((id, i) => id !== banners[i])) {
      banners = next;
      listeners.forEach(listener => listener());
    }
  };
  const clear = (ids: readonly number[]) => {
    ids.forEach(id => store.remove("notices", id));
    waiting = waiting.filter(id => !ids.includes(id));
    show(banners.filter(id => !ids.includes(id)));
  };
  /** The notices past their age go; then, past the limits, the oldest. */
  const prune = () => {
    const perApp = new Map<string, number>();
    let inAll = 0;
    clear(rows()
      .sort((a, b) => b.posted - a.posted || b.id - a.id)
      .filter(row => {
        const ofApp = (perApp.get(row.app) ?? 0) + 1;
        perApp.set(row.app, ofApp);
        inAll += 1;
        // Age takes only what was seen: a clock that is set right after a start in the past would
        // else make a new notice a week old, and gone before anyone saw it.
        return (row.isSeen === 1 && row.posted <= now() - KEPT_MS) || ofApp > KEPT_AN_APP || inAll > KEPT_IN_ALL;
      })
      .map(row => row.id));
  };

  const banner = (row: NoticeRow) => {
    if (isColumnOpen || (doNotDisturb() && !CRITICAL.has(row.kind))) {
      return;
    }
    if (isLocked) {
      if (CRITICAL.has(row.kind)) {
        waiting = [row.id, ...waiting.filter(id => id !== row.id)];
      }
      return;
    }
    const next = [row.id, ...banners.filter(id => id !== row.id)];
    if (next.length > BANNERS_AT_ONCE) {
      // The oldest goes to the column at once: one that may go there before one that waits.
      const kinds = new Map(rows().map(r => [r.id, r.kind]));
      const oldest = [...next].reverse().find(id => !CRITICAL.has(kinds.get(id) ?? null)) ?? next[next.length - 1];
      next.splice(next.indexOf(oldest!), 1);
    }
    show(next);
  };

  const post = (kind: NoticeKind, app: string, data: NoticeData, isQuiet = false) => {
    const old = find(kind, app);
    // No id is used twice in one file: a notice that was removed may still be a banner's on its way out.
    const last = Math.max(Number(store.get("told", "lastId")?.value ?? 0), ...rows().map(row => row.id));
    const id = old?.id ?? last + 1;
    if (!old) {
      store.put("told", { id: "lastId", value: `${id}` });
    }
    const row: NoticeRow = { id, kind, app, appKey: "", data: JSON.stringify(data), posted: now(), isSeen: 0 };
    store.put("notices", row);
    prune();
    if (!isQuiet && (!old || old.isSeen === 1)) {
      banner(row);
    }
  };

  const remove = (kind: NoticeKind) => clear(rows().filter(row => row.kind === kind).map(row => row.id));

  /** A thing that lasts. `mark` says that it is so (and how: a mark that is `worse` than the one
   *  told is told anew), false that it is over. */
  const lasting = (kind: NoticeKind, mark: string | false, data: NoticeData, worse?: string, isQuiet?: boolean) => {
    const told = store.get("told", kind)?.value;
    if (mark === false) {
      if (told !== undefined) {
        store.remove("told", kind);
      }
      remove(kind);
      return;
    }
    if (told === undefined || (mark === worse && told !== worse)) {
      store.put("told", { id: kind, value: mark });
      post(kind, "", data, isQuiet);
      return;
    }
    const row = find(kind, "");
    const text = JSON.stringify(data);
    if (row && row.data !== text) {
      store.put("notices", { ...row, data: text });
    }
  };

  prune();

  return {
    runs: (ends, isInstalled) => {
      if (!isInstalled) {
        return;
      }
      for (const end of ends) {
        // An end stays in the list until the app's next start, and a program that starts again
        // reads it anew: each app's last told start is kept.
        const key = `quit ${end.id}`;
        if (end.how === "fault" && store.get("told", key)?.value !== end.start && isInstalled(end.id)) {
          store.put("told", { id: key, value: end.start });
          post("appQuit", end.id, {});
        }
      }
    },
    session: said => {
      if (!said.lastChangesLost) {
        lasting("changesLost", false, {});
      } else if (store.get("told", "changesLost")?.value !== said.stamp) {
        // Once a session: another stamp is another session's word.
        store.put("told", { id: "changesLost", value: said.stamp });
        post("changesLost", "", {});
      }
    },
    storage: ({ capacity, free, shared }) => {
      // A reading that is not whole says nothing either way.
      if (capacity.kind !== "whole" || free.kind !== "whole" || shared.kind !== "whole") {
        return;
      }
      const usable = free.bytes + shared.bytes;
      const lowAt = Math.min(capacity.bytes / 10, 10 * GIB);
      const outAt = Math.min(capacity.bytes / 20, 2 * GIB);
      const wasOut = store.get("told", "spaceOut") !== undefined;
      const wasLow = wasOut || store.get("told", "spaceLow") !== undefined;
      const isOut = usable < outAt * (wasOut ? SPACE_BACK : 1);
      const isLow = !isOut && usable < lowAt * (wasLow ? SPACE_BACK : 1);
      // As it is written: to 0.1 GB, under 1 GB to 10 MB.
      const step = usable < 1e9 ? 1e7 : 1e8;
      const data = { bytes: Math.floor(usable / step) * step };
      lasting("spaceOut", isOut && (usable < 512 * MIB ? "urgent" : "on"), data, "urgent");
      // Coming back from almost none is no news.
      lasting("spaceLow", isLow && "on", data, undefined, wasOut);
    },
    battery: ({ isPresent, state, warning, percentage }) => {
      // No battery, or on power.
      if (!isPresent || (state !== undefined && state !== "discharging" && state !== "empty")) {
        lasting("battery", false, {});
      } else if (state !== undefined && warning !== undefined) {
        const isShort = warning === "critical" || warning === "action";
        lasting("battery", isShort && "on", percentage === undefined ? {} : { percent: Math.round(percentage) });
      }
    },
    setLocked: locked => {
      if (locked === isLocked) {
        return;
      }
      isLocked = locked;
      if (locked) {
        waiting = banners.filter(id => CRITICAL.has(rows().find(row => row.id === id)?.kind ?? null));
        show([]);
      } else {
        show(waiting.slice(0, BANNERS_AT_ONCE));
        waiting = [];
      }
    },
    setColumnOpen: isOpen => {
      if (isOpen === isColumnOpen) {
        return;
      }
      isColumnOpen = isOpen;
      if (isOpen) {
        show([]);
        // Behind a lock the column shows nobody anything.
        waiting = isLocked ? waiting : [];
        prune();
      } else {
        // What the column showed has been seen. Nothing is shown, or seen, behind a lock.
        rows().filter(row => row.isSeen === 0 && !isLocked).forEach(row => store.put("notices", { ...row, isSeen: 1 }));
      }
    },
    setDoNotDisturb: isOn => {
      if (isOn) {
        store.put("settings", { id: "doNotDisturb", value: "on" });
        const critical = new Set(rows().filter(row => CRITICAL.has(row.kind)).map(row => row.id));
        show(banners.filter(id => critical.has(id)));
      } else {
        store.remove("settings", "doNotDisturb");
      }
    },
    isDoNotDisturb: doNotDisturb,
    clear,
    expire: id => show(banners.filter(other => other !== id)),
    banners: () => banners,
    subscribe: listener => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}
