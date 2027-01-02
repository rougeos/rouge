// The desktop's notices, its own and the apps', and by which rules they come and go
// (kit/docs/proposals/notifications-and-controls.md, sections 4, 6 and 8), with no screen.
//
// Its own (T1781) have five sources: an app's end by a fault, what the account service says to the
// session, the disk's space, the battery and the external disks. There is one notice of a kind at a
// time, for faults one an app, for external disks one a disk.
// - A thing that happens (an app's end) is a new notice; again, it replaces the one there is, and
//   has a banner of its own only if that one was seen.
// - A thing that lasts (little space, a low battery) is told once when it begins: its notice goes
//   when its cause has gone, and one that the person cleared does not come back while it lasts.
//   What was told is kept, so that a start of the program tells nothing twice. A source that
//   cannot say changes nothing.
//
// Of external disks (T2580), from the disk service's file: a disk that vanished while something was
// written or may have been, an eject that failed, a volume that stopped taking writes. The newest word
// of a disk takes the place of the one before. What was told is kept, so that a start of the program
// says nothing twice; and none says that a disk may be taken out, which no notice can keep true.
//
// The offer of the apps the person had open (T1806, D242) lasts until it is answered or the
// compositor offers it no longer. It says how many there are and never which, and is in memory alone:
// the compositor keeps the offer. A person who clears it has said no to it.
//
// A file dialog for another app that failed (T2804), as the portal says it: one notice at a time, of the
// app that asked, and none of the same app within a minute. An app that is not installed is not named, so
// there is none for it.
//
// An app's (T1832) come from the portal's receiver (appNotices.ts), which has counted them, cut their
// texts and asked whether the app may send any. One of an app that is not installed is not shown. One is
// told from another by the app and the app's id for it: a second one of both takes the first one's place.
//
// While a game has game mode (T1961), only the critical ones have a banner. The others are in the list
// at once, and as the mode ends the newest of them have their banners, each once. Which ones wait is in the
// file, so that a start of the program meanwhile loses none. The lock takes them as it takes a banner.
import type { AppEnd, AppNoticeEntry, Battery, FileDialogFailure, SessionNotices, StorageReport, StoredNotices } from "@rouge-kit/system";
import type { Disk, DisksState } from "@rouge-kit/system/disks";
import type { Row, Store, Table } from "@rouge-kit/shell-db";

//
// Types.
//

export type NoticeKind = "appQuit" | "changesLost" | "spaceLow" | "spaceOut" | "battery" | "joinFailed" | "appsLeft" | "disk" | "fileDialog";

/** What the notices keep, in a file that no backup has (the desktop's database, @rouge-kit/shell-db).
 *  A row of an app's notice has the app, the app's id for it, its title and its body; buttons and a
 *  picture come later (T1599, step 4). The desktop's own keep their kind and their values, never their
 *  words: the text is made as it is drawn, in the language of that moment. */
export const NOTICE_TABLES: readonly Table[] = [
  {
    name: "notices",
    columns: `id INTEGER PRIMARY KEY, kind TEXT, app TEXT NOT NULL, appKey TEXT NOT NULL, title TEXT, body TEXT,
      actions TEXT, picture BLOB, data TEXT NOT NULL, posted INTEGER NOT NULL, isSeen INTEGER NOT NULL`,
    file: "notices",
  },
  { name: "told", columns: "id TEXT PRIMARY KEY, value TEXT NOT NULL", file: "notices" },
  { name: "settings", columns: "id TEXT PRIMARY KEY, value TEXT NOT NULL", file: "notices" },
];

/** A row of the table `notices`. */
export type NoticeRow = Row & {
  readonly id: number;
  /** An app's notice has none: only a kind makes one the desktop's own, and no app can give one. */
  readonly kind: NoticeKind | null;
  /** The app it is about or from; empty for the others of the desktop's own. */
  readonly app: string;
  /** An app's own id for its notice. */
  readonly appKey: string;
  /** An app's words; the desktop's own have none (`data`). */
  readonly title: string | null;
  readonly body: string | null;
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
  /** Of a join that failed: the network's name, as it is shown. A notice with one is never written to the file. */
  readonly network?: string;
  /** Of the offer: how many apps it opens, and how many of those that were open have been removed. */
  readonly apps?: number;
  readonly gone?: number;
  /** Of a disk: what its name is made of (`diskName`), and what happened to it. */
  readonly disk?: { readonly name: string | undefined; readonly kind: Disk["kind"]; readonly size: number; readonly number: number };
  readonly what?: "gone" | "fault" | "failed" | "slept";
  /** Of `slept`: a volume was opened since, so the advice to open it and eject it again is over. */
  readonly isReopened?: boolean;
  /** Of a file dialog that failed: which of the three it was. */
  readonly dialog?: FileDialogFailure["case"];
  /** Of an app's notice that is to be kept nowhere: it is a banner, gone with it, and in memory alone. */
  readonly isPassing?: boolean;
}

export interface Notices {
  /** The ends the service manager knows of, and which ids are installed apps (undefined while
   *  that is not known). */
  readonly runs: (ends: readonly AppEnd[], isInstalled: ((id: string) => boolean) | undefined) => void;
  readonly session: (said: SessionNotices) => void;
  readonly storage: (report: StorageReport) => void;
  readonly battery: (battery: Battery) => void;
  readonly disks: (state: DisksState) => void;
  /** A file dialog failed. `isInstalled` is undefined while the installed apps are not known; it is then
   *  to be said again. */
  readonly fileDialog: (failed: FileDialogFailure, isInstalled: ((id: string) => boolean) | undefined) => void;
  /** A join that was asked for failed. A banner alone, kept nowhere, since a network's name says where the
   *  computer is. While the column is open, or a game has game mode, it waits until that is over. */
  readonly joinFailed: (network: string) => void;
  /** The apps of the last session that the compositor offers; none: there is no offer any more. */
  readonly offer: (apps: readonly string[], isInstalled: (id: string) => boolean) => void;
  /** The person takes the offer whose notice this is. */
  readonly openOffer: (id: number) => void;
  /** What the apps sent, the oldest first, or took back. `last`, where there is one, is kept in the same write. */
  readonly fromApps: (entries: readonly AppNoticeEntry[], last: StoredNotices | undefined, isInstalled: (id: string) => boolean) => void;
  /** The `last` that was kept, also by a run of the program before this one. */
  readonly storedOfApps: () => StoredNotices | undefined;
  /** Which apps are installed, by a list that is whole: the notices of an app that was removed go. */
  readonly installed: (isInstalled: (id: string) => boolean) => void;
  readonly setLocked: (isLocked: boolean) => void;
  readonly setColumnOpen: (isOpen: boolean) => void;
  /** Whether a game has game mode. At a start it is said before the lock is, for with neither what waited comes. */
  readonly setGameMode: (isOn: boolean) => void;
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
export const CRITICAL: ReadonlySet<NoticeKind | null> = new Set<NoticeKind>(["changesLost", "spaceOut", "battery", "disk"]);

/** The offer is no critical notice, and yet the lock must not take its one banner: it asks a
 *  question, at the sign-in. Do Not Disturb holds it back as any other. */
const isHeldForUnlock = (kind: NoticeKind | null | undefined, isQuiet: boolean) => CRITICAL.has(kind ?? null) || (kind === "appsLeft" && !isQuiet);

/** How long a notice is kept (the owner's question on T1599 is open: written here alone). */
export const KEPT_MS = 7 * 24 * 60 * 60_000;
/** Of the apps' notices. The desktop's own are not counted, and none of them goes for an app's. */
export const KEPT_AN_APP = 50;
export const KEPT_IN_ALL = 500;
export const BANNERS_AT_ONCE = 3;

const GIB = 1024 ** 3;
const MIB = 1024 ** 2;
/** Above what one reading of the disks can hold, so that no event in it is told again. */
const DISK_EVENTS_KEPT = 200;
/** No second notice of a failed file dialog about one app within this. */
export const ONE_DIALOG_IN_MS = 60_000;
/** Little space is under this on every disk (the owner, T3118: under 10 GB, as it is written to them;
 *  swap files stop growing there too, D583). Almost none is a part of a small disk. */
const LOW_AT = 10e9;
/** Space is free again only this much above where it was called little, so that a disk at the
 *  line does not tell it over and over. */
const SPACE_BACK = 1.1;

//
// Reading.
//

type Grouped = Pick<NoticeRow, "id" | "app" | "posted"> & { readonly kind: string | null };

/** Which group a notice is in: its app's, else its kind's. An app may have the name of a kind as its id. */
export function groupKeyOf({ app, kind }: Pick<Grouped, "app" | "kind">): string {
  return app === "" ? `kind ${kind}` : `app ${app}`;
}

/** The notices as the column lists them: by the app where there is one, else each kind alone, the
 *  newest first in a group, and the group with the newest first. */
export function groupsOf<R extends Grouped>(rows: readonly R[]): R[][] {
  const groups = new Map<string, R[]>();
  for (const row of [...rows].sort((a, b) => b.posted - a.posted || b.id - a.id)) {
    const key = groupKeyOf(row);
    groups.set(key, [...(groups.get(key) ?? []), row]);
  }
  return [...groups.values()];
}

/** The page of Settings that a press on a notice of this kind opens, once Settings has it (`built`,
 *  BUILT_SETTINGS_PAGES). Until then such a notice is no button. */
export function settingsPageOf(kind: NoticeKind | "app" | null, built: readonly string[]): "storage" | undefined {
  return (kind === "spaceLow" || kind === "spaceOut") && built.includes("storage") ? "storage" : undefined;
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

export function createNotices(store: Store, now: () => number, answerOffer: (word: "open" | "dismiss") => void = () => {}): Notices {
  const listeners = new Set<() => void>();
  let banners: readonly number[] = [];
  // The critical notices whose banner the lock took or held back: it comes once the screen is open.
  let waiting: readonly number[] = [];
  // The network of the last join that failed while the column was open, or a game had game mode.
  let missed: string | undefined;
  // Undefined until it is said.
  let isLocked: boolean | undefined;
  let isColumnOpen = false;
  let isGameMode = false;
  // The person has answered the offer: a line of the feed that was on its way may still name it.
  let isOfferAnswered = false;

  const rows = () => store.all<NoticeRow>("notices");
  const isPassing = (row: NoticeRow | undefined) => row !== undefined && dataOf(row).isPassing === true;
  // No id is used twice in one file: a notice that was removed may still be a banner's on its way out.
  let lastId = Math.max(Number(store.get("told", "lastId")?.value ?? 0), ...rows().map(row => row.id));
  const find = (kind: NoticeKind, app: string, appKey = "") => rows().find(row => row.kind === kind && row.app === app && row.appKey === appKey);
  const doNotDisturb = () => store.get("settings", "doNotDisturb") !== undefined;
  /** The notices whose banner waits for a game to end, the first held back first. */
  const held = () => `${store.get("told", "held")?.value ?? ""}`.split(" ").filter(id => id !== "").map(Number);
  const hold = (ids: readonly number[]) => {
    if (ids.length > 0) {
      store.put("told", { id: "held", value: ids.join(" ") });
    } else if (held().length > 0) {
      store.remove("told", "held");
    }
  };

  const show = (next: readonly number[]) => {
    if (next.length !== banners.length || next.some((id, i) => id !== banners[i])) {
      const gone = banners.filter(id => !next.includes(id));
      banners = next;
      gone.filter(id => isPassing(store.get("notices", id))).forEach(id => store.remove("notices", id));
    }
  };
  /** All that a call from outside changes is one change: one write to the file, and the screen is told once.
   *  Where a part of it throws nothing of it is left, or a banner with no row would keep its place for good. */
  const whole = <A extends readonly unknown[]>(run: (...args: A) => void) => (...args: A): void => {
    const before = { banners, waiting };
    try {
      store.together(() => run(...args));
    } catch (error) {
      ({ banners, waiting } = before);
      throw error;
    }
    if (banners !== before.banners) {
      listeners.forEach(listener => listener());
    }
  };
  const clear = (ids: readonly number[]) => {
    ids.forEach(id => store.remove("notices", id));
    waiting = waiting.filter(id => !ids.includes(id));
    show(banners.filter(id => !ids.includes(id)));
  };
  /** The notices past their age go; then, of the apps' past the limits, the oldest. */
  const prune = () => {
    const perApp = new Map<string, number>();
    let inAll = 0;
    clear(rows()
      // A clock that was set back leaves notices from later than now: they are no newer than one of now.
      .sort((a, b) => Math.min(b.posted, now()) - Math.min(a.posted, now()) || b.id - a.id)
      .filter(row => !isPassing(row))
      .filter(row => {
        // Age takes only what was seen: a clock that is set right after a start in the past would
        // else make a new notice a week old, and gone before anyone saw it.
        const isOld = row.isSeen === 1 && row.posted <= now() - KEPT_MS;
        if (isOld || row.kind !== null) {
          return isOld;
        }
        const ofApp = (perApp.get(row.app) ?? 0) + 1;
        perApp.set(row.app, ofApp);
        if (ofApp > KEPT_AN_APP) {
          return true;
        }
        inAll += 1;
        return inAll > KEPT_IN_ALL;
      })
      .map(row => row.id));
  };

  const banner = (row: NoticeRow) => {
    // The lock first: behind it an open column shows nobody anything.
    if (isLocked) {
      if (isHeldForUnlock(row.kind, doNotDisturb())) {
        waiting = [row.id, ...waiting.filter(id => id !== row.id)];
      }
      return;
    }
    if (isColumnOpen || (doNotDisturb() && !CRITICAL.has(row.kind))) {
      return;
    }
    if (isGameMode && !CRITICAL.has(row.kind)) {
      hold([...held().filter(id => id !== row.id), row.id]);
      return;
    }
    const all = new Map(rows().map(r => [r.id, r]));
    // An app has one banner: its newest takes the place of the one before.
    const isOfTheSame = (other: NoticeRow | undefined) => row.kind === null && other?.kind === null && other.app === row.app;
    const next = [row.id, ...banners.filter(id => id !== row.id && !isOfTheSame(all.get(id)))];
    if (next.length > BANNERS_AT_ONCE) {
      // The oldest goes to the column at once: one that may go there before one that waits.
      const oldest = [...next].reverse().find(id => !CRITICAL.has(all.get(id)?.kind ?? null)) ?? next[next.length - 1];
      next.splice(next.indexOf(oldest!), 1);
    }
    show(next);
  };

  /** The banners that waited come, if nothing holds them back any more. */
  const release = () => {
    if (isLocked || isGameMode || isColumnOpen) {
      return;
    }
    const ids = held();
    hold([]);
    // (One that was cleared, or that its app took back, is no row any more.)
    ids.flatMap(id => rows().find(row => row.id === id) ?? []).forEach(banner);
    if (missed !== undefined) {
      tellJoinFailed(missed);
      missed = undefined;
    }
  };

  const newId = () => {
    lastId += 1;
    store.put("told", { id: "lastId", value: `${lastId}` });
    return lastId;
  };

  const post = (kind: NoticeKind, app: string, data: NoticeData, isQuiet = false, appKey = "") => {
    const old = find(kind, app, appKey);
    const row: NoticeRow = {
      id: old?.id ?? newId(), kind, app, appKey, title: null, body: null, data: JSON.stringify(data), posted: now(), isSeen: 0,
    };
    store.put("notices", row);
    prune();
    if (!isQuiet && (!old || old.isSeen === 1)) {
      banner(row);
    }
  };

  const fromApp = ({ app, id: appKey, notice }: AppNoticeEntry) => {
    const old = rows().find(row => row.kind === null && row.app === app && row.appKey === appKey);
    if (!notice) {
      clear(old ? [old.id] : []);
      return;
    }
    const { title, body, isQuiet, isTransient } = notice;
    // A clock that was set back would keep one from the future at the top.
    const said = { kind: null, app, appKey, title, body, data: "{}", posted: Math.min(notice.posted, now()) };
    if (isTransient) {
      const isInPlace = isPassing(old);
      if (old && !isInPlace) {
        clear([old.id]);
      }
      // Nothing says that it is new, for it is in no list.
      const row: NoticeRow = { ...said, id: old && isInPlace ? old.id : newId(), data: JSON.stringify({ isPassing: true }), isSeen: 1 };
      store.putInMemory("notices", row);
      if (!isQuiet && !isInPlace) {
        banner(row);
      }
      if (!banners.includes(row.id)) {
        clear([row.id]);
      }
      return;
    }
    const row: NoticeRow = { ...said, id: old?.id ?? newId(), isSeen: 0 };
    store.put("notices", row);
    if (!isQuiet && !banners.includes(row.id) && (!old || old.isSeen === 1)) {
      banner(row);
    }
  };

  const tellJoinFailed = (network: string) => {
    remove("joinFailed");
    const row: NoticeRow = {
      id: newId(), kind: "joinFailed", app: "", appKey: "", title: null, body: null,
      data: JSON.stringify({ isPassing: true, network }), posted: now(), isSeen: 1,
    };
    store.putInMemory("notices", row);
    banner(row);
    if (!banners.includes(row.id)) {
      clear([row.id]);
    }
  };

  /** A changed row, written back where it is: the offer's is in memory alone. */
  const keep = (row: NoticeRow) => (row.kind === "appsLeft" ? store.putInMemory("notices", row) : store.put("notices", row));

  const offer = (apps: readonly string[], isInstalled: (id: string) => boolean) => {
    if (apps.length === 0) {
      isOfferAnswered = false;
      remove("appsLeft");
      return;
    }
    if (isOfferAnswered) {
      return;
    }
    const count = apps.filter(isInstalled).length;
    if (count === 0) {
      remove("appsLeft");
      return;
    }
    const data = JSON.stringify({ apps: count, gone: apps.length - count });
    const old = find("appsLeft", "");
    if (old) {
      if (old.data !== data) {
        keep({ ...old, data });
      }
      return;
    }
    const row: NoticeRow = { id: newId(), kind: "appsLeft", app: "", appKey: "", title: null, body: null, data, posted: now(), isSeen: 0 };
    keep(row);
    banner(row);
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

  const disks = ({ disks: attached, ejected, vanished }: DisksState) => {
    const told: string[] = JSON.parse(`${store.get("told", "disks")?.value ?? "[]"}`);
    const before = told.length;
    const tell = (event: string, attachment: string, disk: Pick<Disk, "name" | "kind" | "size" | "number">, what: NoticeData["what"]) => {
      if (!told.includes(event)) {
        told.push(event);
        const { name, kind, size, number } = disk;
        post("disk", "", { disk: { name: name?.text, kind, size, number }, what }, false, attachment);
      }
    };
    for (const disk of attached) {
      for (const { opening, readOnly } of disk.volumes) {
        if (readOnly === "fault") {
          tell(`fault ${disk.attachment} ${opening}`, disk.attachment, disk, "fault");
        }
      }
    }
    for (const end of ejected) {
      if (end.end === "failed") {
        tell(`eject ${end.attachment} ${end.eject}`, end.attachment, end, end.isAfterSleep ? "slept" : "failed");
      }
    }
    // Last: of a disk that has gone, that is the word that stays.
    for (const gone of vanished) {
      if (gone.wasWriting !== "no") {
        tell(`vanished ${gone.attachment} ${gone.vanished}`, gone.attachment, gone, "gone");
      }
    }
    if (told.length !== before) {
      store.put("told", { id: "disks", value: JSON.stringify(told.slice(-DISK_EVENTS_KEPT)) });
    }
    const isReopened = (attachment: string) =>
      ejected.some(end => end.attachment === attachment && end.end === "done") ||
      attached.some(disk => disk.attachment === attachment && disk.volumes.some(({ state }) => state === "opening" || state === "open" || state === "closing"));
    for (const row of rows().filter(row => row.kind === "disk")) {
      const data = dataOf(row);
      if (data.what === "slept" && !data.isReopened && isReopened(row.appKey)) {
        store.put("notices", { ...row, data: JSON.stringify({ ...data, isReopened: true }) });
      }
    }
  };

  whole(prune)();

  return {
    disks: whole(disks),
    fileDialog: whole((failed, isInstalled) => {
      const word = `${failed.run} ${failed.number}`;
      // Read again, also by the next start of the program.
      if (!isInstalled || store.get("told", "fileDialog")?.value === word) {
        return;
      }
      store.put("told", { id: "fileDialog", value: word });
      const key = `fileDialog ${failed.app}`;
      const before = Number(store.get("told", key)?.value ?? Number.NEGATIVE_INFINITY);
      // (A clock that was set back would else keep an app's notices away.)
      if (!isInstalled(failed.app) || (now() >= before && now() - before < ONE_DIALOG_IN_MS)) {
        return;
      }
      store.put("told", { id: key, value: `${now()}` });
      remove("fileDialog");
      post("fileDialog", failed.app, { dialog: failed.case });
    }),
    runs: whole((ends, isInstalled) => {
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
    }),
    session: whole(said => {
      if (!said.lastChangesLost) {
        lasting("changesLost", false, {});
      } else if (store.get("told", "changesLost")?.value !== said.stamp) {
        // Once a session: another stamp is another session's word.
        store.put("told", { id: "changesLost", value: said.stamp });
        post("changesLost", "", {});
      }
    }),
    storage: whole(({ capacity, free, shared }) => {
      // A reading that is not whole says nothing either way.
      if (capacity.kind !== "whole" || free.kind !== "whole" || shared.kind !== "whole") {
        return;
      }
      const usable = free.bytes + shared.bytes;
      const outAt = Math.min(capacity.bytes / 20, 2 * GIB);
      const wasOut = store.get("told", "spaceOut") !== undefined;
      const wasLow = wasOut || store.get("told", "spaceLow") !== undefined;
      const isOut = usable < outAt * (wasOut ? SPACE_BACK : 1);
      const isLow = !isOut && usable < LOW_AT * (wasLow ? SPACE_BACK : 1);
      // As it is written: to 0.1 GB, under 1 GB to 10 MB.
      const step = usable < 1e9 ? 1e7 : 1e8;
      const data = { bytes: Math.floor(usable / step) * step };
      lasting("spaceOut", isOut && (usable < 512 * MIB ? "urgent" : "on"), data, "urgent");
      // Coming back from almost none is no news.
      lasting("spaceLow", isLow && "on", data, undefined, wasOut);
    }),
    battery: whole(({ isPresent, state, warning, percentage }) => {
      // No battery, or on power.
      if (!isPresent || (state !== undefined && state !== "discharging" && state !== "empty")) {
        lasting("battery", false, {});
      } else if (state !== undefined && warning !== undefined) {
        const isShort = warning === "critical" || warning === "action";
        lasting("battery", isShort && "on", percentage === undefined ? {} : { percent: Math.round(percentage) });
      }
    }),
    joinFailed: whole(network => {
      if ((isColumnOpen || isGameMode) && !isLocked) {
        missed = network;
      } else {
        tellJoinFailed(network);
      }
    }),
    offer: whole(offer),
    openOffer: id => {
      // Pressed twice: the second finds no notice.
      if (find("appsLeft", "")?.id !== id) {
        return;
      }
      whole(clear)([id]);
      isOfferAnswered = true;
      answerOffer("open");
    },
    fromApps: whole((entries, last, isInstalled) => {
      entries.filter(entry => isInstalled(entry.app)).forEach(fromApp);
      prune();
      if (last) {
        store.put("told", { id: "appsStored", value: `${last.stored} ${last.run}` });
      }
    }),
    storedOfApps: () => {
      const [, stored, run] = /^(\d+) (.+)$/.exec(store.get<Row & { value: string }>("told", "appsStored")?.value ?? "") ?? [];
      return stored && run ? { run, stored: Number(stored) } : undefined;
    },
    installed: whole(isInstalled => clear(rows().filter(row => row.app !== "" && !isInstalled(row.app)).map(row => row.id))),
    setLocked: whole(locked => {
      if (locked === isLocked) {
        return;
      }
      isLocked = locked;
      if (locked) {
        missed = undefined;
        // (Not at the start, where the lock is not known: that says nothing of a game yet.)
        if (isGameMode) {
          hold([]);
        }
        waiting = banners.filter(id => isHeldForUnlock(rows().find(row => row.id === id)?.kind, false));
        show([]);
      } else {
        show(isColumnOpen ? [] : waiting.slice(0, BANNERS_AT_ONCE));
        waiting = [];
        release();
      }
    }),
    setColumnOpen: whole(isOpen => {
      if (isOpen === isColumnOpen) {
        return;
      }
      isColumnOpen = isOpen;
      if (isOpen) {
        show([]);
        // Behind a lock the column shows nobody anything.
        waiting = isLocked ? waiting : [];
        // What the list shows needs no banner.
        hold(isLocked ? held() : []);
        prune();
      } else {
        // What the column showed has been seen. Nothing is shown, or seen, behind a lock.
        rows().filter(row => row.isSeen === 0 && !isLocked).forEach(row => keep({ ...row, isSeen: 1 }));
        release();
      }
    }),
    setGameMode: whole(isOn => {
      isGameMode = isOn;
      release();
    }),
    setDoNotDisturb: whole(isOn => {
      if (isOn) {
        store.put("settings", { id: "doNotDisturb", value: "on" });
        const critical = new Set(rows().filter(row => CRITICAL.has(row.kind)).map(row => row.id));
        show(banners.filter(id => critical.has(id)));
      } else {
        store.remove("settings", "doNotDisturb");
      }
    }),
    isDoNotDisturb: doNotDisturb,
    clear: ids => {
      const offered = find("appsLeft", "");
      whole(clear)(ids);
      if (offered && ids.includes(offered.id)) {
        isOfferAnswered = true;
        answerOffer("dismiss");
      }
    },
    expire: whole(id => show(banners.filter(other => other !== id))),
    banners: () => banners,
    subscribe: listener => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

/** Where the keyboard goes in the column's list when the notice that has it is cleared: the one to
 *  give it, of those shown `now`: the one that has come to the place of the
 *  one that had it, which is the next one, or the one before where it was the last. None where it is
 *  still shown, was not in the list, or nothing is shown. */
export function focusAfter(before: readonly number[], now: readonly number[], had: number): number | undefined {
  const at = before.indexOf(had);
  return at < 0 || now.includes(had) ? undefined : now[Math.min(at, now.length - 1)];
}

/** A group in the column's list, by which the list draws it. */
export interface GroupPlace {
  readonly key: string;
  readonly newest: number;
  /** How often the group has left its place for another. The list draws it anew each time. */
  readonly turn: number;
}

/** The places of the groups `now`, after those drawn `before`. A group whose newest notice is another
 *  than it was, one having come or gone, and that belongs elsewhere among the others for it, takes a
 *  new turn: it leaves where it was and comes in where it belongs, and does not travel across the
 *  others. `before` itself where nothing differs. */
export function placesAfter(before: readonly GroupPlace[], groups: readonly (readonly Pick<Grouped, "id" | "app" | "kind">[])[]): readonly GroupPlace[] {
  const keys = groups.map(group => groupKeyOf(group[0]!));
  const was = before.map(place => place.key);
  const over = (order: readonly string[], key: string, common: readonly string[]) =>
    order.slice(0, order.indexOf(key)).filter(other => common.includes(other)).sort().join("\n");
  const common = keys.filter(key => was.includes(key));
  const next = groups.map((group, i): GroupPlace => {
    const key = keys[i]!;
    const old = before[was.indexOf(key)];
    const isMoved = !!old && group[0]!.id !== old.newest && over(was, key, common) !== over(keys, key, common);
    return { key, newest: group[0]!.id, turn: (old?.turn ?? 0) + (isMoved ? 1 : 0) };
  });
  const isSame = next.length === before.length && next.every((place, i) => place.key === was[i] && place.newest === before[i]!.newest && place.turn === before[i]!.turn);
  return isSame ? before : next;
}
