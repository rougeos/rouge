// What is plugged in, as the disk service writes it for each person (T2034,
// os/services/disks/com.rougeos.Disks.varlink, "The file"): each value checked, its words in this
// package's names. A file that is not understood is `unknown`, which is never "there are no disks".
//
// A volume's folder is not part of the state: an app has a volume's folder from `disks.open`, open,
// and never a path.
//
// The names are a stranger's text and a person's private matter: they are in no log line and no error,
// and printing a value does not show them. That holds for the names of disks and of the other accounts.
import { countOf, fieldsOf, listOf, textOf, truthOf, type Fields } from "./serviceRead.ts";
import { StrangerName } from "./strangerName.ts";

export type DiskKind = "stick" | "disk" | "card" | "optical";

/** `opening`: under way. `closing`: let go of what is in it now. `failed`: it can be tried again. A
 *  state that is newer than this is `notReadable`. It is no word about damage: never call such a drive
 *  broken, and never offer to erase it because of this. */
export type VolumeState = "closed" | "opening" | "open" | "closing" | "encrypted" | "notReadable" | "failed";

/** `notClean`: another computer did not close it properly, or nobody can tell whether a Windows sleeps
 *  on it. `hibernated`: one does. A change made here before it wakes would be lost, so its disk is only
 *  read; its Restart ends that, and its Shut Down often does not. */
export type ReadOnly = "switch" | "fileSystem" | "notClean" | "hibernated" | "fault" | "other";

/** `soon`: about to be closed because nobody uses it: who only looks lets go now. `closed`: it was
 *  closed for that, and is opened at its next use. `other`: a word that is newer than this: let go, and
 *  take nothing up again by yourself. Absent: it is not at rest, nor about to be. */
export type VolumeRest = "soon" | "closed" | "other";

/** Whether the disk as a whole can be taken out as it is. Only `safe` is a yes: never show `notKnown`
 *  as one. What was said for an earlier `since` is over. */
export interface TakingOut {
  readonly now: "safe" | "notSafe" | "notKnown";
  /** New at each change of `now`. Absent: not said. */
  readonly since: number | undefined;
  /** With `notSafe`. Absent: not known. */
  readonly why: "writing" | "open" | undefined;
}

export type AskedBy = "person" | "signOut" | "shutdown" | "other";

/** `done`: everything was written and nothing was open. Whether the disk can be taken out now is
 *  `canBeTakenOut`, never this alone. */
export type EjectEnd = "done" | "busy" | "gone" | "failed";

export type Writing = "no" | "yes" | "notKnown";

/** What its maker or whoever named it wrote: only to show, through `diskName` and `volumeName`.
 *  Printed, it does not show its text. */
export class DiskText extends StrangerName {
  /** False: something of it was replaced or cut off. */
  readonly isExact: boolean;

  constructor(text: string, isExact: boolean) {
    super(text);
    this.isExact = isExact;
  }
}

/** The sign-in name of another account on this computer: `text` is what `accounts.list` has as
 *  `signInName`, where the name to show is. Printed, it does not show its text. */
export class AccountName extends StrangerName {}

/** One person's view of a volume: what somebody else has open is `closed` here. */
export interface Volume {
  /** The attachment and the place on the disk: what `disks.open` takes. */
  readonly volume: string;
  readonly name: DiskText | undefined;
  /** 1, or more for the next with the same name. */
  readonly number: number;
  /** As the system calls it, such as `exfat`. */
  readonly fileSystem: string | undefined;
  /** In bytes. */
  readonly size: number;
  readonly state: VolumeState;
  /** Of an open or closing one: another at each opening. */
  readonly opening: number | undefined;
  /** Of an open or closing one that cannot be written to. */
  readonly readOnly: ReadOnly | undefined;
  readonly rest: VolumeRest | undefined;
}

export interface Closing {
  /** The eject's number: its end has the same one. */
  readonly eject: number;
  readonly askedBy: AskedBy;
  /** Somebody else asked for this eject. Absent: not so, or not said. */
  readonly askedByOther: AccountName | undefined;
  /** Written to the disk since it began: something moves. How much is left is not known. */
  readonly writtenBytes: number;
}

export interface Disk {
  /** One plugging in: what `disks.eject` takes. The same disk put back is another one. */
  readonly attachment: string;
  readonly name: DiskText | undefined;
  readonly number: number;
  readonly kind: DiskKind;
  readonly size: number;
  /** Somebody else has it open and it is theirs alone: nothing can be asked of it, and it lists no
   *  volumes. Only of a service where people cannot share a disk. */
  readonly isUsedByAnother: boolean;
  /** Everybody else who has it open, in the order of their openings. Never the person asking. */
  readonly alsoOpenFor: readonly AccountName[];
  readonly volumes: readonly Volume[];
  /** While it is being ejected. */
  readonly closing: Closing | undefined;
  /** `notKnown` with a service that does not say it. */
  readonly takingOut: TakingOut;
}

/** A volume as it was, of a disk that was ejected or has gone. */
export interface VolumeLabel {
  readonly volume: string;
  readonly name: DiskText | undefined;
  readonly number: number;
  readonly size: number;
}

/** A disk as it was, in the lists of what was ejected or has gone. */
export interface FormerDisk {
  readonly attachment: string;
  readonly name: DiskText | undefined;
  readonly number: number;
  readonly kind: DiskKind;
  readonly size: number;
  readonly volumes: readonly VolumeLabel[];
}

export interface EjectedDisk extends FormerDisk {
  /** Another for each eject, and higher: say something once for each. */
  readonly eject: number;
  readonly askedBy: AskedBy;
  /** Somebody else asked for it. Absent: not so, or not said. */
  readonly askedByOther: AccountName | undefined;
  readonly end: EjectEnd;
  /** With `busy`: the volumes still held, by the person asking or by somebody else. */
  readonly busy: readonly string[];
  /** With `busy`: everybody else who holds one of them. What the person asking holds is still `open`
   *  in `disks`. Empty: nobody else, or not said. */
  readonly heldBy: readonly AccountName[];
  /** With `failed`: the computer slept while the disk was open, and nothing else speaks against it. */
  readonly isAfterSleep: boolean;
  /** With `done`. `on`: the disk was not switched off, as a card in a reader. */
  readonly power: "off" | "on" | undefined;
}

/** A disk that was taken out without an eject. */
export interface VanishedDisk extends FormerDisk {
  /** Another for each: say something once for each. */
  readonly vanished: number;
  readonly wasOpen: boolean;
  /** `no` beside a failed eject does not mean that nothing was lost. */
  readonly wasWriting: Writing;
  /** Nobody need have touched it. */
  readonly isDuringSleep: boolean;
}

export interface DisksState {
  /** What is plugged in, in the order it came. */
  readonly disks: readonly Disk[];
  /** The last eject of each disk that had one, 20 at the most. */
  readonly ejected: readonly EjectedDisk[];
  readonly vanished: readonly VanishedDisk[];
}

/** The file: the state, and what only this package uses of it. */
export interface DisksFile {
  readonly state: DisksState;
  /** By volume, of those that are open or closing. */
  readonly folders: ReadonlyMap<string, string>;
  /** Of two readings, the one with the higher number is the newer one. */
  readonly written: number;
}

const VERSION = 1;
/** 32 disks of 32 volumes and two lists of 20, with names of 64 characters. */
export const DISKS_MAX_FILE = 4 * 1024 * 1024;

const optional = <T>(v: unknown, read: (v: unknown) => T): T | undefined => (v === undefined ? undefined : read(v));

function wordOf<T>(words: Readonly<Record<string, T>>, v: unknown, otherwise: T): T {
  const word = textOf(v);
  return Object.hasOwn(words, word) ? words[word]! : otherwise;
}

const KINDS: Readonly<Record<string, DiskKind>> = { stick: "stick", disk: "disk", card: "card", optical: "optical" };
const STATES: Readonly<Record<string, VolumeState>> = {
  closed: "closed", opening: "opening", open: "open", closing: "closing", encrypted: "encrypted", not_readable: "notReadable", failed: "failed",
};
const READ_ONLY: Readonly<Record<string, ReadOnly>> = { switch: "switch", file_system: "fileSystem", not_clean: "notClean", hibernated: "hibernated", fault: "fault" };
const ASKED: Readonly<Record<string, AskedBy>> = { person: "person", sign_out: "signOut", shutdown: "shutdown" };
const RESTS: Readonly<Record<string, VolumeRest>> = { soon: "soon", closed: "closed" };
const SAFETY: Readonly<Record<string, TakingOut["now"]>> = { safe: "safe", not_safe: "notSafe", not_known: "notKnown" };
const WHY: Readonly<Record<string, "writing" | "open">> = { writing: "writing", open: "open" };
const ENDS: Readonly<Record<string, EjectEnd>> = { done: "done", busy: "busy", gone: "gone", failed: "failed" };
const WRITING: Readonly<Record<string, Writing>> = { no: "no", yes: "yes", not_known: "notKnown" };

const readAccount = (v: unknown): AccountName => new AccountName(textOf(v));
const readAccounts = (v: unknown): readonly AccountName[] => optional(v, (names) => listOf(names, readAccount)) ?? [];

function readName(v: unknown): DiskText {
  const o = fieldsOf(v);
  return new DiskText(textOf(o.text), truthOf(o.is_exact));
}

/** A field that is not there, an older service's, is not known. So is a `safe` with no number. */
function readTakingOut(v: unknown): TakingOut {
  const o = v === undefined ? {} : fieldsOf(v);
  const since = optional(o.since, countOf);
  const now = since === undefined || o.now === undefined ? "notKnown" : wordOf(SAFETY, o.now, "notKnown");
  return { now, since, why: now === "notSafe" ? optional(o.why, (why) => wordOf(WHY, why, undefined)) : undefined };
}

/** What a disk, a volume and their former selves all say of themselves. */
function readNamed(o: Fields) {
  return { name: optional(o.name, readName), number: countOf(o.number), size: countOf(o.size) };
}

function readLabel(v: unknown): VolumeLabel {
  const o = fieldsOf(v);
  return { volume: textOf(o.volume), ...readNamed(o) };
}

function readFormer(o: Fields): FormerDisk {
  return { attachment: textOf(o.attachment), kind: wordOf(KINDS, o.kind, "disk"), ...readNamed(o), volumes: listOf(o.volumes, readLabel) };
}

function readEjected(v: unknown): EjectedDisk {
  const o = fieldsOf(v);
  return {
    ...readFormer(o),
    eject: countOf(o.eject),
    askedBy: wordOf(ASKED, o.asked_by, "other"),
    askedByOther: optional(o.asked_by_other, readAccount),
    // An end that is newer than this is not one after which a disk is taken out.
    end: wordOf(ENDS, o.end, "failed"),
    busy: optional(o.busy, (busy) => listOf(busy, textOf)) ?? [],
    heldBy: readAccounts(o.held_by),
    isAfterSleep: optional(o.after_sleep, truthOf) ?? false,
    power: optional(o.power, (power) => (textOf(power) === "off" ? "off" : "on")),
  };
}

function readVanished(v: unknown): VanishedDisk {
  const o = fieldsOf(v);
  return {
    ...readFormer(o),
    vanished: countOf(o.vanished),
    wasOpen: truthOf(o.was_open),
    wasWriting: wordOf(WRITING, o.was_writing, "notKnown"),
    isDuringSleep: truthOf(o.during_sleep),
  };
}

/** The file's text. It throws at what is not one, a version not known here included. */
export function readDisksFile(text: string): DisksFile {
  const o = fieldsOf(JSON.parse(text));
  if (o.version !== VERSION) throw new Error("another version");
  // Said in each file: a service is replaced while the computer runs.
  const isShared = optional(o.can, (words) => listOf(words, textOf))?.includes("shared_open") ?? false;
  const folders = new Map<string, string>();

  const readVolume = (v: unknown): Volume => {
    const volume = fieldsOf(v);
    const id = textOf(volume.volume);
    const folder = optional(volume.folder, textOf);
    if (folder !== undefined) folders.set(id, folder);
    return {
      volume: id,
      ...readNamed(volume),
      fileSystem: optional(volume.file_system, textOf),
      state: wordOf(STATES, volume.state, "notReadable"),
      opening: optional(volume.opening, countOf),
      readOnly: optional(volume.read_only, (word) => wordOf(READ_ONLY, word, "other")),
      rest: optional(volume.rest, (word) => wordOf(RESTS, word, "other")),
    };
  };
  const readClosing = (v: unknown): Closing => {
    const closing = fieldsOf(v);
    return {
      eject: countOf(closing.eject),
      askedBy: wordOf(ASKED, closing.asked_by, "other"),
      askedByOther: optional(closing.asked_by_other, readAccount),
      writtenBytes: countOf(closing.written),
    };
  };
  const readDisk = (v: unknown): Disk => {
    const disk = fieldsOf(v);
    const usedBy = optional(disk.used_by, readAccount);
    // An older service names one, in `used_by` alone.
    const others = disk.also_open_for === undefined && usedBy ? [usedBy] : readAccounts(disk.also_open_for);
    return {
      attachment: textOf(disk.attachment),
      ...readNamed(disk),
      kind: wordOf(KINDS, disk.kind, "disk"),
      isUsedByAnother: !isShared && usedBy !== undefined,
      alsoOpenFor: others,
      volumes: listOf(disk.volumes, readVolume),
      closing: optional(disk.closing, readClosing),
      takingOut: readTakingOut(disk.taking_out),
    };
  };

  return {
    state: { disks: listOf(o.disks, readDisk), ejected: listOf(o.ejected, readEjected), vanished: listOf(o.vanished, readVanished) },
    folders,
    written: countOf(o.written),
  };
}

/** The number of the eject after which the disk can be taken out now, or undefined where that cannot
 *  be said. Read it when the sentence is drawn: an eject that ended `done` says nothing of a volume
 *  opened since. A notice that waits shows only while the answer is still its own number.
 *
 *  It is undefined too while somebody else has the disk open (`alsoOpenFor`). Show neither "free" nor
 *  "in use" then: whether it can be taken out is not known until an eject of its own has ended. */
export function canBeTakenOut({ disks, ejected }: DisksState, attachment: string): number | undefined {
  const last = ejected.find((disk) => disk.attachment === attachment);
  if (last?.end !== "done") return undefined;
  const now = disks.find((disk) => disk.attachment === attachment);
  // A disk that stays on stays in the list: one that is not there is gone, or is somebody else's.
  if (now === undefined) return last.power === "off" ? last.eject : undefined;
  const isInUse = now.isUsedByAnother || now.alsoOpenFor.length > 0 || now.closing !== undefined || now.volumes.some(
    (volume) => volume.opening !== undefined || volume.state === "opening" || volume.state === "open" || volume.state === "closing",
  );
  return isInUse ? undefined : last.eject;
}
