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
import { fieldsOf, countOf } from "./serviceRead.ts";
import { followStateFile, readStateOnce, reread, type FollowedState, type StateFile } from "./stateFile.ts";
import { DISKS_MAX_FILE, readDisksFile, type DisksFile, type DisksState, type ReadOnly } from "./disksState.ts";
import type { OwnSource } from "./sources.ts";

export { canBeTakenOut, DiskText } from "./disksState.ts";
export type {
  AskedBy, Closing, Disk, DiskKind, DisksState, EjectedDisk, EjectEnd, FormerDisk, ReadOnly, VanishedDisk, Volume, VolumeLabel,
  VolumeState, Writing,
} from "./disksState.ts";
export { diskName, volumeName } from "./diskNames.ts";

/** `gone`: no such volume or disk any more. `behind`: somebody else is at the screen. `inUse`:
 *  somebody else has this disk open. `closing`: it is being ejected, or the computer is going down.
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
}

export type OpenVolumeResult =
  | OpenedVolume
  /** It was tried and did not succeed. It can be tried again. */
  | { readonly kind: "notOpened" }
  | DisksNotDone;

export type EjectDiskResult =
  /** Whether it can be taken out now is `canBeTakenOut`, when the sentence is drawn. */
  | { readonly kind: "done"; readonly eject: number; readonly power: "off" | "on" | undefined }
  /** `volumes` are still held; the others are closed now. */
  | { readonly kind: "busy"; readonly eject: number; readonly volumes: readonly string[] }
  | { readonly kind: "gone"; readonly eject: number }
  /** Not everything may have been written. */
  | { readonly kind: "failed"; readonly eject: number; readonly isAfterSleep: boolean }
  | DisksNotDone;

export interface DisksCallOptions {
  /** Ends the wait when aborted. What was asked goes on. */
  readonly signal?: AbortSignal;
}

export interface Disks {
  /** `noService`: there is no disk service here. It and `unknown` are not "no disks": say that disks
   *  are not available. */
  readonly state: OwnSource<DisksState>;
  /** Opens a volume, by its `volume`. May take 40 seconds. */
  readonly open: (volume: string, options?: DisksCallOptions) => Promise<OpenVolumeResult>;
  /** Ejects a whole disk, by its `attachment`. It has no limit in time: what is left is written
   *  first. */
  readonly eject: (attachment: string, options?: DisksCallOptions) => Promise<EjectDiskResult>;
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

const wordOf = <T extends string>(words: Readonly<Record<string, T>>, word: unknown): T | "other" =>
  typeof word === "string" && Object.hasOwn(words, word) ? words[word]! : "other";

/** How a call ended when its answer says that nothing was done. Undefined: the file has to say. */
function notDone(result: ServiceResult<unknown>): DisksNotDone | undefined {
  if (result.kind === "notSent") {
    if (result.reason === "notAllowed") return { kind: "refused", reason: "notAllowed" };
    return { kind: "unavailable", reason: result.reason === "noService" || result.reason === "busy" ? result.reason : "other" };
  }
  if (result.kind !== "failed") return undefined;
  const { error, parameters } = result;
  if (error === `${NAME}.Refused`) return { kind: "refused", reason: wordOf(REFUSED, parameters.reason) };
  if (error === `${NAME}.Unavailable`) return { kind: "unavailable", reason: wordOf(UNAVAILABLE, parameters.reason) };
  if (error === `${NAME}.BadRequest` || error.startsWith("org.varlink.service.")) return { kind: "refused", reason: "other" };
  return undefined;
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
  const openCall: ServiceMethod<{ readonly volume: string }, unknown> = { service, method: "Open", timeoutMs: OPEN_MS, read: fieldsOf };
  const ejectCall: ServiceMethod<{ readonly attachment: string }, number> = {
    service, method: "Eject", timeoutMs: Infinity, read: (answer) => countOf(fieldsOf(answer).eject),
  };
  const stateFile: StateFile<DisksFile> = { file, maxBytes: DISKS_MAX_FILE, read: readDisksFile };
  /** Every watch of the file, for what has to be read again when a call ends. */
  const following = new Set<FollowedState>();

  const follow = (onState: (state: DisksState) => void, onNoService: () => void, onUnknown: () => void) => {
    const followed = followStateFile(
      { file, maxBytes: DISKS_MAX_FILE, read: (text) => readDisksFile(text).state }, onState, onNoService, onUnknown,
    );
    following.add(followed);
    return () => {
      following.delete(followed);
      followed.end();
    };
  };

  /** `folder` of `opening`, with its signal, followed until it is closed. */
  const opened = (folder: Folder, state: DisksState, volume: string, opening: number): OpenedVolume => {
    const { disk, volume: { readOnly } } = volumeOf(state, volume)!;
    const { attachment } = disk;
    let letGo = new AbortController();
    let seen = ejectOf(state, attachment)?.eject ?? 0;

    const look = (state: DisksState) => {
      const found = volumeOf(state, volume);
      const ejected = ejectOf(state, attachment)?.eject ?? 0;
      // An eject that ended and was not seen under way: what was held before it goes too.
      const isMissed = ejected > seen;
      seen = Math.max(seen, ejected);
      const isHere = found !== undefined && found.volume.opening === opening && found.volume.state === "open" && !found.disk.closing;
      if (!isHere || isMissed) letGo.abort();
      if (isHere && letGo.signal.aborted) letGo = new AbortController();
    };
    const lost = () => letGo.abort();
    look(state);
    const stop = follow(look, lost, lost);

    return {
      kind: "opened",
      opening,
      readOnly,
      untilClosing: () => letGo.signal,
      folder: {
        get fd() {
          return folder.fd;
        },
        use: folder.use,
        close: () => {
          stop();
          letGo.abort();
          return folder.close();
        },
      },
    };
  };

  /** The interface's three steps, for a volume that the file has open. */
  const proven = async (volume: string): Promise<OpenedVolume | undefined> => {
    // Step 1. The reply's own path is not used: it can be old, and after a lost reply there is none.
    const first = await readStateOnce(stateFile);
    if (first.kind !== "value") return undefined;
    const before = volumeOf(first.value.state, volume)?.volume;
    const path = first.value.folders.get(volume);
    if (before?.state !== "open" || before.opening === undefined || path === undefined) return undefined;
    // Step 2.
    const folder = await folderAt(path);
    if (!folder) return undefined;
    let answer: OpenedVolume | undefined;
    try {
      if (!(await isMountRoot(folder))) return undefined;
      // Step 3.
      const after = await readStateOnce(stateFile);
      if (after.kind !== "value") return undefined;
      const now = volumeOf(after.value.state, volume)?.volume;
      if (now?.opening !== before.opening || (now.state !== "open" && now.state !== "closing")) return undefined;
      answer = opened(folder, after.value.state, volume, before.opening);
      return answer;
    } catch {
      return undefined;
    } finally {
      if (!answer) await folder.close();
    }
  };

  const open: Disks["open"] = async (volume, { signal } = {}) => {
    const result = await callService(openCall, { volume }, { signal });
    const refused = notDone(result);
    if (refused) return refused;
    const answer = signal?.aborted ? undefined : await proven(volume);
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
    const number = result.kind === "done" ? result.value
      : result.kind === "failed" && typeof result.parameters.eject === "number" ? result.parameters.eject : undefined;
    const end = signal?.aborted ? undefined : await endOf(attachment, previous, number, signal);
    await reread(following);
    if (!end) return { kind: "notKnown" };
    switch (end.end) {
      case "done":
        return { kind: "done", eject: end.eject, power: end.power };
      case "busy":
        return { kind: "busy", eject: end.eject, volumes: end.busy };
      case "gone":
        return { kind: "gone", eject: end.eject };
      case "failed":
        return { kind: "failed", eject: end.eject, isAfterSleep: end.isAfterSleep };
    }
  };

  return {
    state: {
      family: `disks ${file}`,
      name: "disks.state",
      observe: (onValue, onNoService, onUnknown) => follow(onValue, onNoService, onUnknown),
    },
    open,
    eject,
  };
}

/** The disks of the person the app runs as. */
export const disks: Disks = disksAt({ file: `/run/rouge/disks/${process.getuid?.()}/state.json`, socket: "/run/rouge-disks/disks" });
