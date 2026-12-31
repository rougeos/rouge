// External disks (T2035): what is plugged in, a volume opened and a disk ejected, by the base's disk
// service (T2034, os/services/disks/com.rougeos.Disks.varlink), which alone speaks to what mounts
// them. `disks.state` is how things are (useSystemValue). What is shown is that, never what a call
// said: the service writes the file before it answers.
//
// A volume is had as an open folder that was proven to be of one opening, never as a path: the three
// steps of the interface are here. And an eject that was there before a call is never its end.
//
// No path and no name of a disk is in a log line or an error.
import { openFolder, type Folder } from "@rouge-kit/fs";
import { callService, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import { callFailureOf } from "./serviceEnd.ts";
import { fieldsOf, countOf, textOf, type Fields } from "./serviceRead.ts";
import { followStateFile, readStateOnce, reread, type FollowedState, type StateFile } from "./stateFile.ts";
import { AccountName, DISKS_MAX_FILE, readDisksFile, type DisksFile, type DisksState, type ReadOnly } from "./disksState.ts";
import type { OwnSource } from "./sources.ts";

export { AccountName, canBeTakenOut, DiskText } from "./disksState.ts";
export type {
  AskedBy, Closing, Disk, DiskKind, DisksState, EjectedDisk, EjectEnd, FormerDisk, ReadOnly, TakingOut, VanishedDisk, Volume,
  VolumeLabel, VolumeRest, VolumeState, Writing,
} from "./disksState.ts";
export { diskName, volumeName } from "./diskNames.ts";

/** `gone`: no such volume or disk any more. `behind`: somebody else is at the screen. `inUse`:
 *  somebody else has this disk, and people cannot share one here. `closing`: it is being ejected, or the computer is going down.
 *  `notAllowed`: this app may not ask (a sandboxed one). */
export type DisksRefusal = "gone" | "behind" | "locked" | "inUse" | "encrypted" | "notReadable" | "closing" | "notAllowed" | "other";

/** Nothing was done, and it can be asked again later. `busy`: too much is asked at once. */
export type DisksUnavailable = "noService" | "notRunning" | "busy" | "other";

export type DisksNotDone =
  /** Not accepted: nothing was done. */
  | { readonly kind: "refused"; readonly reason: DisksRefusal }
  | { readonly kind: "unavailable"; readonly reason: DisksUnavailable }
  /** It is not known how it ended. The state says how things are. */
  | { readonly kind: "notKnown" };

export interface OpenedVolume {
  readonly kind: "opened";
  /** The volume's root, open: work from it. Whoever asked closes it. */
  readonly folder: Folder;
  /** Another at each opening. */
  readonly opening: number;
  readonly readOnly: ReadOnly | undefined;
  /** The signal for what is held from now on, to ask for at each use:
   *  `holdEntries(folder, names, { signal: opened.untilClosing() })`. It is aborted when the disk begins
   *  to be ejected, or has been without that being seen, when the volume goes, and at `folder.close()`.
   *  After an eject that ended `busy` it gives a new one, for the same folder; while one is under way, an
   *  aborted one. */
  readonly untilClosing: () => AbortSignal;
  /** As `untilClosing`, for who only looks: it is aborted at an eject and also when the volume is
   *  about to be closed because nobody uses it, or was. Then close `folder`. What a person works with
   *  is held on `untilClosing`: holding it has the rest given up. One that is opened while a rest is
   *  being tried is not aborted for that try: its folder is a use. */
  readonly untilRest: () => AbortSignal;
  /** Takes the volume up once more after a rest that was given up, without an Open: ask when the
   *  state shows this `opening` with no `rest`. It looks once, and can be asked after `folder.close()`. */
  readonly again: () => Promise<TakeUpResult>;
}

export type TakeUpResult =
  /** A new one, with a folder of its own. */
  | OpenedVolume
  /** The file says `soon`, still or again: ask when `rest` is gone. */
  | { readonly kind: "resting" }
  /** It was closed for the rest, or a newer word was seen: `disks.open` at the next use of the person's. */
  | { readonly kind: "rested" }
  /** `gone`: not this opening any more. `closing`: an eject began, or has ended since. `inUse`:
   *  as for `disks.open`. */
  | { readonly kind: "refused"; readonly reason: "gone" | "closing" | "inUse" }
  | { readonly kind: "notOpened" };

export type OpenVolumeResult =
  | OpenedVolume
  /** It was tried and did not succeed. It can be tried again. */
  | { readonly kind: "notOpened" }
  | DisksNotDone;

/** An eject that was tried, and how it ended. */
interface EjectTried {
  readonly eject: number;
  /** Somebody else had asked for it already, and this call waited for theirs. */
  readonly askedByOther: AccountName | undefined;
}

export type EjectDiskResult =
  /** Whether it can be taken out now is `canBeTakenOut`, when the sentence is drawn. */
  | EjectTried & { readonly kind: "done"; readonly power: "off" | "on" | undefined }
  /** `volumes` are still held, by the person asking or by those in `heldBy`; the others are closed
   *  now, for everybody. */
  | EjectTried & { readonly kind: "busy"; readonly volumes: readonly string[]; readonly heldBy: readonly AccountName[] }
  | EjectTried & { readonly kind: "gone" }
  /** Not everything may have been written. */
  | EjectTried & { readonly kind: "failed"; readonly isAfterSleep: boolean }
  | DisksNotDone;

export interface DisksCallOptions {
  /** Ends the wait when aborted. What was asked goes on. */
  readonly signal?: AbortSignal;
}

export interface OpenVolumeOptions extends DisksCallOptions {
  /** The volume may be closed when nobody uses it: follow `untilRest`. It rests only where every
   *  `open` of the opening agreed. */
  readonly canRest?: boolean;
}

/** What is held for a document. `notNeeded`: it is on no open volume of an external disk, or there
 *  is no disk service. `notKept`: it is on one, which could not be had now; it is tried again after
 *  an eject that ends `busy`, at a new opening and when the state is back. Neither is a reason not to
 *  open the document. */
export type DocumentHold =
  | { readonly kind: "notNeeded" }
  | { readonly kind: "kept" | "notKept"; readonly volume: string };

export interface KeptDocument {
  /** What is held once the first try is over: up to 40 seconds, so do not make the document wait. */
  readonly held: Promise<DocumentHold>;
  /** The document is closed. Resolves once nothing is held for it. */
  readonly release: () => Promise<void>;
}

export interface Disks {
  /** `noService`: there is no disk service here. It and `unknown` are not "no disks": say that disks
   *  are not available. */
  readonly state: OwnSource<DisksState>;
  /** Whether a disk can be taken out as it is, for the moment a sentence that says so is drawn: `state`
   *  can be late, and somebody else may have opened the disk since. The file is read once more, and
   *  the answer is yes only where it says `safe` with the same `since` as the state that the sentence was
   *  made from. No service, an older one and a file older than one already read are no yes. Draw
   *  nothing before the answer, and go on following `state`: this says nothing of the next moment. */
  readonly isSafeNow: (attachment: string, since: number | undefined) => Promise<boolean>;
  /** Opens a volume, by its `volume`. May take 40 seconds. */
  readonly open: (volume: string, options?: OpenVolumeOptions) => Promise<OpenVolumeResult>;
  /** Ejects a whole disk, by its `attachment`. It has no limit in time: what is left is written
   *  first. */
  readonly eject: (attachment: string, options?: DisksCallOptions) => Promise<EjectDiskResult>;
  /** Keeps the drive of the document at `path` from resting while it is open: for one that is read by
   *  name again later, with nothing held open between. An eject goes through as it would. */
  readonly keepFor: (path: string) => KeptDocument;
}

export interface DisksPlaces {
  /** The state file. */
  readonly file: string;
  readonly socket: string;
  /** For a stand-in, whose folders are no mounts: whether the open folder is the root of one. */
  readonly isMountRoot?: (folder: Folder) => Promise<boolean>;
}

const NAME = "com.rougeos.Disks";
/** An opening ends within 30 seconds (the interface file: "wait 40"). */
const OPEN_MS = 40_000;

const REFUSED: Readonly<Record<string, DisksRefusal>> = {
  gone: "gone", behind: "behind", locked: "locked", in_use: "inUse", encrypted: "encrypted", not_readable: "notReadable",
  closing: "closing", not_allowed: "notAllowed",
};
const UNAVAILABLE: Readonly<Record<string, DisksUnavailable>> = { not_running: "notRunning", busy: "busy" };

/** How a call ended when its answer says that nothing was done. Undefined: the file has to say. */
function notDone(result: ServiceResult<unknown>): DisksNotDone | undefined {
  if (result.kind === "done") return undefined;
  const failure = callFailureOf(result, NAME, REFUSED, UNAVAILABLE);
  if (failure.kind === "notKnown") return undefined;
  if (failure.kind === "refused") return failure;
  return { kind: "unavailable", reason: failure.reason === "notSent" ? "other" : failure.reason };
}

/** The interface's step 2. Its mount's number differs from the one of what holds it: that tells a
 *  mount's root from a folder in it, also where both are of one device. The parent is only reached
 *  (O_PATH), so one that may not be listed is no hindrance. */
async function isRootOfMount(folder: Folder): Promise<boolean> {
  const { constants } = process.getBuiltinModule("node:fs");
  const { open, readFile } = process.getBuiltinModule("node:fs/promises");
  /** Node names no O_PATH; the number is the same on x86_64 and aarch64. */
  const O_PATH = 0o10000000;
  const mountOf = async (fd: number) => /^mnt_id:\s*(\d+)$/m.exec(await readFile(`/proc/self/fdinfo/${fd}`, "utf8"))?.[1];
  const used = await folder.use(async (path) => {
    const parent = await open(`${path}/..`, O_PATH | constants.O_DIRECTORY);
    try {
      const [own, above] = [await mountOf(folder.fd), await mountOf(parent.fd)];
      return own !== undefined && above !== undefined && own !== above;
    } finally {
      await parent.close();
    }
  });
  return used.kind === "used" && used.value;
}

/** The folder at `path`, open. Undefined where there is none to open. */
async function folderAt(path: string): Promise<Folder | undefined> {
  const { constants } = process.getBuiltinModule("node:fs");
  const { open } = process.getBuiltinModule("node:fs/promises");
  let handle;
  try {
    handle = await open(path, constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW);
  } catch {
    return undefined;
  }
  try {
    const opened = await openFolder(handle, ".");
    return opened.kind === "opened" ? opened.folder : undefined;
  } finally {
    await handle.close();
  }
}

const volumeOf = (state: DisksState, volume: string) => {
  for (const disk of state.disks) {
    const found = disk.volumes.find((v) => v.volume === volume);
    if (found) return { disk, volume: found };
  }
  return undefined;
};

const ejectOf = (state: DisksState, attachment: string) => state.ejected.find((disk) => disk.attachment === attachment);

/** The service at `places`: for a test, a stand-in's. An app takes `disks`. */
export function disksAt({ file, socket, isMountRoot = isRootOfMount }: DisksPlaces): Disks {
  const service = { interface: NAME, socket: { path: socket } };
  const openCall: ServiceMethod<{ readonly volume: string; readonly rests?: boolean }, unknown> =
    { service, method: "Open", timeoutMs: OPEN_MS, read: fieldsOf };
  /** What a reply and a NotEjected say of the eject they end. */
  const ejectSaid = ({ eject, asked_by_other: other }: Fields) => ({
    eject: countOf(eject),
    askedByOther: other === undefined ? undefined : new AccountName(textOf(other)),
  });
  /** A NotEjected's, which `callService` has not read: what is not understood says nothing. */
  const failedSaid = (parameters: Fields) => {
    try {
      return ejectSaid(parameters);
    } catch {
      return undefined;
    }
  };
  const ejectCall: ServiceMethod<{ readonly attachment: string }, ReturnType<typeof ejectSaid>> = {
    service, method: "Eject", timeoutMs: Infinity, read: (answer) => ejectSaid(fieldsOf(answer)),
  };
  /** The openings of which a newer word was seen at `rest`: nothing takes them up by itself. */
  const newerRests = new Set<number>();
  /** Every reading of the file goes through here. */
  const readFile = (text: string): DisksFile => {
    const read = readDisksFile(text);
    for (const { opening, rest } of read.state.disks.flatMap((disk) => disk.volumes)) {
      if (rest === "other" && opening !== undefined) newerRests.add(opening);
    }
    return read;
  };
  /** The highest `written` that was told, or read for `isSafeNow`. */
  let newest = 0;
  /** The state as it is told. */
  const tellable = (text: string): DisksState => {
    const { state, written } = readFile(text);
    if (written >= newest) {
      newest = written;
      return state;
    }
    // Not the newest word: nothing in it says that a disk can be taken out.
    const disks = state.disks.map((disk) => ({ ...disk, takingOut: { now: "notKnown" as const, since: undefined, why: undefined } }));
    return { ...state, disks, ejected: [] };
  };
  const stateFile: StateFile<DisksFile> = { file, maxBytes: DISKS_MAX_FILE, read: readFile };
  /** Every watch of the file, for what has to be read again when a call ends. */
  const following = new Set<FollowedState>();

  const follow = (
    onState: (state: DisksState) => void, onNoService: () => void, onUnknown: () => void, read = tellable,
  ) => {
    const followed = followStateFile({ file, maxBytes: DISKS_MAX_FILE, read }, onState, onNoService, onUnknown);
    following.add(followed);
    return () => {
      following.delete(followed);
      followed.end();
    };
  };

  /** `folder` of `opening`, with its signals, followed until it is closed. */
  const opened = (folder: Folder, state: DisksState, volume: string, opening: number): OpenedVolume => {
    const { disk, volume: { readOnly, rest } } = volumeOf(state, volume)!;
    const { attachment } = disk;
    const ejectedBefore = ejectOf(state, attachment)?.eject ?? 0;
    let closing = new AbortController();
    let resting = new AbortController();
    let seen = ejectedBefore;
    let word = rest;
    let isClosed = false;
    let stop: (() => void) | undefined;

    const letGo = () => {
      closing.abort();
      resting.abort();
    };
    const look = (state: DisksState) => {
      const found = volumeOf(state, volume);
      const ejected = ejectOf(state, attachment)?.eject ?? 0;
      // An eject that ended and was not seen under way: what was held before it goes too.
      const isMissed = ejected > seen;
      seen = Math.max(seen, ejected);
      const next = found?.volume.rest;
      // A closed handle is only followed until the rest that was being tried has ended: a newer word in
      // its place is noted where the file is read.
      if (isClosed) {
        if (next !== "soon") stop?.();
        return;
      }
      const isThere = found !== undefined && !found.disk.closing;
      const isOpen = isThere && found.volume.opening === opening && found.volume.state === "open";
      // Closed for the rest is no end of what is held: nothing was, or it would not have closed.
      const isAtRest = isThere && found.volume.state === "closed" && next !== undefined;
      // What was held before a missed eject goes, and the volume that is still open gets new signals.
      if (isMissed || (!isOpen && !isAtRest)) letGo();
      if (next !== undefined && next !== word) resting.abort();
      word = next;
      if (isOpen && closing.signal.aborted) closing = new AbortController();
      if (isOpen && next === undefined && resting.signal.aborted) resting = new AbortController();
    };
    const lost = () => {
      letGo();
      if (isClosed) stop?.();
    };
    look(state);
    stop = follow(look, lost, lost);

    /** What the file says against taking the folder up again, if anything. */
    const against = (state: DisksState): Exclude<TakeUpResult, OpenedVolume> | undefined => {
      const disk = state.disks.find((d) => d.attachment === attachment);
      if ((ejectOf(state, attachment)?.eject ?? 0) > ejectedBefore || disk?.closing) return { kind: "refused", reason: "closing" };
      if (disk?.isUsedByAnother) return { kind: "refused", reason: "inUse" };
      const now = disk?.volumes.find((v) => v.volume === volume);
      if (newerRests.has(opening) || (now?.state === "closed" && now.rest !== undefined)) return { kind: "rested" };
      if (now?.state !== "open" || now.opening !== opening) return { kind: "refused", reason: "gone" };
      return now.rest === undefined ? undefined : { kind: "resting" };
    };

    /** The interface's three steps without an Open, the folder being the file's for this opening. */
    const again = async (): Promise<TakeUpResult> => {
      const first = await readStateOnce(stateFile);
      if (first.kind !== "value") return { kind: "notOpened" };
      const path = first.value.folders.get(volume);
      const answer = against(first.value.state) ?? await prove(
        path, (folder, state) => against(state) ?? opened(folder, state, volume, opening),
      );
      await reread(following);
      return answer;
    };

    return {
      kind: "opened",
      opening,
      readOnly,
      untilClosing: () => closing.signal,
      untilRest: () => resting.signal,
      again,
      folder: {
        get fd() {
          return folder.fd;
        },
        use: folder.use,
        close: () => {
          isClosed = true;
          letGo();
          if (word !== "soon") stop?.();
          return folder.close();
        },
      },
    };
  };

  /** Steps 2 and 3: the folder at `path` open, where it is a mount's root, and the file read afresh.
   *  The folder is closed unless the answer is an opened volume, which has it then. */
  const prove = async <Answer extends { readonly kind: string }>(
    path: string | undefined, answerOf: (folder: Folder, state: DisksState) => Answer,
  ): Promise<Answer | { readonly kind: "notOpened" }> => {
    const folder = path === undefined ? undefined : await folderAt(path);
    if (!folder) return { kind: "notOpened" };
    let isKept = false;
    try {
      if (!(await isMountRoot(folder))) return { kind: "notOpened" };
      const after = await readStateOnce(stateFile);
      if (after.kind !== "value") return { kind: "notOpened" };
      const answer = answerOf(folder, after.value.state);
      isKept = answer.kind === "opened";
      return answer;
    } catch {
      return { kind: "notOpened" };
    } finally {
      if (!isKept) await folder.close();
    }
  };

  /** The interface's three steps, for a volume that the file has open. */
  const proven = async (volume: string): Promise<OpenedVolume | undefined> => {
    // Step 1. The reply's own path is not used: it can be old, and after a lost reply there is none.
    const first = await readStateOnce(stateFile);
    if (first.kind !== "value") return undefined;
    const before = volumeOf(first.value.state, volume)?.volume;
    const opening = before?.opening;
    if (before?.state !== "open" || opening === undefined) return undefined;
    const answer = await prove<OpenedVolume | { readonly kind: "notOpened" }>(first.value.folders.get(volume), (folder, state) => {
      const now = volumeOf(state, volume)?.volume;
      return now?.opening === opening && (now.state === "open" || now.state === "closing")
        ? opened(folder, state, volume, opening) : { kind: "notOpened" };
    });
    return answer.kind === "opened" ? answer : undefined;
  };

  const isSafeNow: Disks["isSafeNow"] = async (attachment, since) => {
    const read = await readStateOnce({ ...stateFile, read: tellable });
    const disk = read.kind === "value" ? read.value.disks.find((d) => d.attachment === attachment) : undefined;
    return disk?.takingOut.now === "safe" && disk.takingOut.since === since;
  };

  const open: Disks["open"] = async (volume, { signal, canRest = false } = {}) => {
    let result = await callService(openCall, canRest ? { volume, rests: true } : { volume }, { signal });
    // An older service does not take the word, and has done nothing.
    if (canRest && result.kind === "failed" && result.error === `${NAME}.BadRequest`) {
      result = await callService(openCall, { volume }, { signal });
    }
    const refused = notDone(result);
    if (refused) return refused;
    const answer = signal?.aborted ? undefined : await proven(volume);
    // A use of the person's: what a newer word held back is over.
    if (answer) newerRests.delete(answer.opening);
    await reread(following);
    if (answer && !signal?.aborted) return answer;
    await answer?.folder.close();
    // A call that was answered failed; of one that was not, nothing is known.
    return result.kind === "done" || result.kind === "failed" && result.error === `${NAME}.NotOpened`
      ? { kind: "notOpened" }
      : { kind: "notKnown" };
  };

  /** The end of an eject of `attachment` above `previous`, once the file has one and no eject is under
   *  way; undefined where it has none. `atLeast`: the number the call was answered with, whose end
   *  is enough whatever began since. */
  const endOf = (attachment: string, previous: number, atLeast: number | undefined, signal: AbortSignal | undefined) =>
    new Promise<ReturnType<typeof ejectOf>>((resolve) => {
      let stop: (() => void) | undefined;
      let isOver = false;
      const finish = (end: ReturnType<typeof ejectOf>) => {
        isOver = true;
        signal?.removeEventListener("abort", give);
        stop?.();
        resolve(end);
      };
      const give = () => finish(undefined);
      signal?.addEventListener("abort", give);
      stop = follow(
        (state) => {
          const last = ejectOf(state, attachment);
          const newer = last !== undefined && last.eject > previous ? last : undefined;
          const isUnderWay = state.disks.some((disk) => disk.attachment === attachment && disk.closing !== undefined);
          if (!isUnderWay || (atLeast !== undefined && newer !== undefined && newer.eject >= atLeast)) finish(newer);
        },
        give, give,
        // An eject's end is looked for in whatever is read.
        (text) => readFile(text).state,
      );
      if (isOver) stop();
    });

  const eject: Disks["eject"] = async (attachment, { signal } = {}) => {
    // What the file has before the call is not the call's end.
    const before = await readStateOnce(stateFile);
    if (before.kind !== "value") return { kind: "unavailable", reason: "notRunning" };
    const previous = ejectOf(before.value.state, attachment)?.eject ?? 0;
    const result = await callService(ejectCall, { attachment }, { signal });
    const refused = notDone(result);
    if (refused) return refused;
    const reply = result.kind === "done" ? result.value
      : result.kind === "failed" ? failedSaid(result.parameters) : undefined;
    const end = signal?.aborted ? undefined : await endOf(attachment, previous, reply?.eject, signal);
    await reread(following);
    if (!end) return { kind: "notKnown" };
    // The end may be a later eject's than the reply's, which then says nothing of it.
    const askedByOther = end.askedByOther ?? (reply?.eject === end.eject ? reply.askedByOther : undefined);
    const tried = { eject: end.eject, askedByOther };
    switch (end.end) {
      case "done":
        return { kind: "done", ...tried, power: end.power };
      case "busy":
        return { kind: "busy", ...tried, volumes: end.busy, heldBy: end.heldBy };
      case "gone":
        return { kind: "gone", ...tried };
      case "failed":
        return { kind: "failed", ...tried, isAfterSleep: end.isAfterSleep };
    }
  };

  const keepFor: Disks["keepFor"] = (path) => {
    const ending = new AbortController();
    let document = path;
    let id = "";
    let latest: DisksFile | undefined;
    /** The volume, held open. */
    let kept: OpenedVolume | undefined;
    /** The opening and the ejects so far of the last try: one try for each, so no refusal is asked
     *  again and again. */
    let tried: string | undefined;
    let taking: Promise<void> | undefined;
    let closed: Promise<unknown> = Promise.resolve();
    let followed: FollowedState | undefined;

    const isIn = (folder: string | undefined) =>
      folder !== undefined && (document === folder || document.startsWith(`${folder}/`));
    const drop = () => {
      if (!kept) return;
      closed = Promise.all([closed, kept.folder.close()]);
      kept = undefined;
    };
    /** The opening and the ejects so far, where the volume can be held now. */
    const now = () => {
      const found = latest && volumeOf(latest.state, id);
      if (!found || found.disk.closing || found.volume.state !== "open" || found.volume.rest === "other"
        || !isIn(latest!.folders.get(id))) return undefined;
      const { opening } = found.volume;
      return { opening: opening!, key: `${opening} ${ejectOf(latest!.state, found.disk.attachment)?.eject ?? 0}` };
    };
    /** Lets go and takes up as the last state says. It alone decides, from this one watch: the held
     *  folder's own signals come from another, which can see what this one does not. */
    const settle = () => {
      const next = now();
      if (kept && next?.key !== tried) drop();
      if (ending.signal.aborted || kept || taking || !next || next.key === tried) return;
      // A newer word holds back what is not a use of the person's: only the first try is one.
      if (tried !== undefined && newerRests.has(next.opening)) return;
      tried = next.key;
      taking = take().finally(() => {
        taking = undefined;
        settle();
      });
    };
    const take = async () => {
      const result = await open(id, { canRest: true, signal: ending.signal });
      if (result.kind !== "opened") return;
      if (ending.signal.aborted || result.untilClosing().aborted) return result.folder.close();
      kept = result;
    };

    const start = async (): Promise<DocumentHold> => {
      const first = await readStateOnce(stateFile);
      if (first.kind !== "value") return { kind: "notNeeded" };
      const { realpath } = process.getBuiltinModule("node:fs/promises");
      document = await realpath(path).catch(() => path);
      const volume = [...first.value.folders].find(([, folder]) => isIn(folder))?.[0];
      if (volume === undefined || ending.signal.aborted) return { kind: "notNeeded" };
      id = volume;
      latest = first.value;
      settle();
      followed = followStateFile(stateFile, (file) => {
        latest = file;
        settle();
      }, lost, lost);
      following.add(followed);
      await taking;
      return { kind: kept ? "kept" : "notKept", volume };
    };
    const lost = () => {
      latest = undefined;
      // Let go, and what is read next is tried again.
      drop();
      if (tried !== undefined) tried = "";
    };
    const held = start();

    return {
      held,
      release: async () => {
        ending.abort();
        drop();
        await held;
        if (followed) {
          following.delete(followed);
          followed.end();
        }
        await taking;
        await closed;
      },
    };
  };

  return {
    state: {
      family: `disks ${file}`,
      name: "disks.state",
      observe: (onValue, onNoService, onUnknown) => follow(onValue, onNoService, onUnknown),
    },
    isSafeNow,
    open,
    eject,
    keepFor,
  };
}

/** The disks of the person the app runs as. */
export const disks: Disks = disksAt({ file: `/run/rouge/disks/${process.getuid?.()}/state.json`, socket: "/run/rouge-disks/disks" });
