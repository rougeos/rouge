// A copy of a folder with all it holds, as one transfer (T3072; D536, D549).
// Everything is read and made through open folders and identities: a folder
// that is moved, renamed or replaced under the walk never sends a write
// elsewhere. Linux only, as Kit's folder operations are.
//
// When the copy ends as incomplete:
// - an item that was counted at the start is not in the source when its folder
//   is read (removed, renamed or moved since), or cannot be read, or changes
//   while it is read;
// - an item that was copied is not in the destination, or is another one, when
//   the second walk looks;
// - a socket, a pipe or a device is there, which is not copied.
// What does not count: an item added to the source after its folder was read,
// one removed or edited after it was copied, and anything that someone else
// puts into the destination beside the copies.
import { fsync, futimes, type BigIntStats } from "node:fs";
import { lstat, lutimes, readdir, readlink, stat, symlink } from "node:fs/promises";
import { promisify } from "node:util";
import {
  copyAttributes, copyWithoutReplacing, createFolder, identifyEntries, openFolder, type Folder, type NotKept, type OpenDirectory,
} from "@rouge-kit/fs";
import { nameKey } from "./byteNames.ts";
import type { ByItems } from "./transferProgress.ts";

/** What the destination folder holds, once Files has made it (or may have). */
export interface FolderCounts {
  /** Files and links that arrived. */
  readonly copied: number;
  /** Files, links and special files there were. Omitted where not all could be counted. */
  readonly total?: number;
  /** Sockets, pipes and devices, which are not copied. Among the failures. */
  readonly special: number;
  /** Items that did not arrive, or that could not be confirmed. */
  readonly failures: number;
  /** The first of them: a path below the folder, as Files keys (for
   *  `displayName`, part by part), and why. */
  readonly missing: readonly { readonly path: string; readonly reason: string }[];
  /** The identity of the folder made, in hex, to find it again (Show in Files). */
  readonly item?: string;
  /** Said of an incomplete copy: permissions or details are not all there either. */
  readonly isNotKept?: true;
}

// `copied` means the whole walk was verified. Every other answer with
// `folder` leaves a folder at the destination that is not complete.
export type FolderCopyResult = { readonly folder?: FolderCounts; readonly committedBytes?: number } & (
  | { readonly kind: "copied"; readonly completedBytes: number; readonly isShared: boolean; readonly isFolderUnverified?: true; readonly notKept?: readonly NotKept[] }
  | { readonly kind: "exists"; readonly isFolder: true }
  | { readonly kind: "canceled" | "missing" | "notRegular" | "otherItem" | "intoItself" | "unsupported" }
  | { readonly kind: "noSpace"; readonly side: "to" }
  | { readonly kind: "invalidName"; readonly name: "from" | "to" }
  | { readonly kind: "failed"; readonly code?: string; readonly side?: "from" | "to" }
);

export interface FolderCopyProgress {
  readonly phase: "discovering" | "copying" | "finalizing";
  /** Bytes written. Data that the two files share is not written, and leaves the total. */
  readonly completedBytes: number;
  readonly totalBytes?: number;
  /** Files and links. While discovering, the total grows. */
  readonly items: { readonly copied: number; readonly total?: number };
  /** Set from the first file whose data was shared, to the end of the copy. */
  readonly byItems?: ByItems;
  /** The identity of the folder made, in hex, as soon as there is one: a copy that is cut off
   *  leaves nothing else to find it by. */
  readonly item?: string;
}

export interface FolderCopyOptions {
  /** The folder the person chose, as `identifyEntries` gave it. */
  readonly item: Uint8Array;
  readonly signal: AbortSignal;
  readonly onProgress?: (progress: FolderCopyProgress) => void;
}

const kit = { copyAttributes, copyWithoutReplacing, createFolder, identifyEntries, openFolder };

// Two folders stay open for each level. The queue runs two transfers at once,
// so folder copies hold 768 descriptors at most, below the usual limit of
// 1024 that a process starts with. What is deeper is said to be missing.
export const MAX_DEPTH = 192;
const BATCH = 256;
const MISSING_AT_MOST = 20;
const PROGRESS_MS = 100;
// The destination cannot take anything more: going on would only repeat it.
const ENDS_THE_COPY = new Set(["EROFS", "ENOENT", "EIO"]);

const changeTimes = promisify(futimes);
const sync = promisify(fsync);
// What says that the disk did not take it. A volume that cannot sync a folder says something else.
const NOT_ON_DISK = new Set(["EIO", "ENOSPC", "EDQUOT", "EROFS"]);

/** Puts a folder's entries on the disk, so that what is called copied is still there after a loss
 *  of power. Rejects where the disk did not take them. */
export async function flush(fd: number) {
  try {
    await sync(fd);
  } catch (error) {
    if (NOT_ON_DISK.has(codeOf(error))) throw error;
  }
}

class Halt {
  readonly result: FolderCopyResult;
  constructor(result: FolderCopyResult) {
    this.result = result;
  }
}

/** A folder that gets its attributes and permissions once the whole copy is there. */
interface Later {
  readonly path: readonly Buffer[];
  readonly source: Uint8Array;
  readonly made: Uint8Array;
}

interface Entry {
  readonly name: Buffer;
  readonly identity?: Uint8Array;
  /** Why nothing is known of it. */
  readonly problem?: string;
  readonly facts?: BigIntStats;
}

const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const below = (directory: string, name: Buffer) => Buffer.concat([Buffer.from(directory + "/"), name]);
const seconds = (nanoseconds: bigint) => Number(nanoseconds) / 1e9;
const codeOf = (error: unknown) => (error as NodeJS.ErrnoException).code ?? "EIO";
// Lists of names are kept as one buffer for each folder, so that the memory of
// a large tree stays small. A name holds neither NUL nor "/".
const pathKey = (path: readonly Buffer[]) => path.map(name => name.toString("latin1")).join("/");
const pack = (parts: readonly string[]) => Buffer.from(parts.join("\0"), "latin1");
const unpack = (packed: Buffer) => packed.length ? packed.toString("latin1").split("\0") : [];

async function within<T>(folder: Folder, task: (path: string) => Promise<T>) {
  const used = await folder.use(task);
  if (used.kind !== "used") throw new Halt({ kind: "unsupported" });
  return used.value;
}

/** One per Files session: its copies know each other's new folders. */
export function folderCopier(ops: typeof kit = kit) {
  // The folders that running copies have made, by identity. A copy that
  // would read one of them would copy its own work, or another's half-made one.
  const beingMade = new Set<string>();

  return async function copyFolder(
    from: OpenDirectory & { readonly fd: number }, name: string | Uint8Array,
    to: OpenDirectory & { readonly fd: number }, targetName: string | Uint8Array,
    { item, signal, onProgress }: FolderCopyOptions,
  ): Promise<FolderCopyResult> {
    const sourceName = Buffer.from(name);
    const copyName = Buffer.from(targetName);
    const made = new Set<string>();
    // Made by other copies before this one started: half there when asked for.
    const halfThere = new Set(beingMade);
    // A later paste's folder in the source is not part of what was asked for.
    const isLater = (key: string) => beingMade.has(key) && !halfThere.has(key) && !made.has(key);
    // What the first walk saw, by the folder's path below the top.
    const counted = new Map<string, Buffer>();
    const missing: { path: string; reason: string }[] = [];
    let failures = 0;
    // The folders made that lack something, at any depth, as `pathKey` gives them.
    const lacking = new Set<string>();
    const notKept = new Set<NotKept>();
    let special = 0;
    let copied = 0;
    // Where the progress went over from bytes to items: the items copied by then, and how far the bar was.
    let sharedFrom: { readonly copied: number; readonly fraction: number } | undefined;
    let isCountUnknown = false;
    let totalItems = 0;
    let totalBytes = 0;
    let writtenBytes = 0;
    let shownBytes = 0;
    let phase: FolderCopyProgress["phase"] = "discovering";
    let reportedAt = -Infinity;
    let topIdentity: Uint8Array | undefined;
    let isFolderMade = false;
    let isMoved = false;
    // Deepest first, as they are finished.
    const later: Later[] = [];

    function report(force = false) {
      const now = performance.now();
      if (!onProgress || signal.aborted || (!force && now - reportedAt < PROGRESS_MS)) return;
      reportedAt = now;
      const isKnown = phase !== "discovering" && !isCountUnknown;
      const total = isCountUnknown ? undefined : phase === "discovering" ? totalItems : Math.max(totalItems, copied);
      // The bar goes on from where the bytes had it, and covers the rest by items: never back, never a jump.
      const byItems: ByItems | undefined = sharedFrom && {
        fraction: total === undefined ? undefined
          : sharedFrom.fraction + (1 - sharedFrom.fraction) * (copied - sharedFrom.copied) / (total - sharedFrom.copied),
      };
      onProgress({
        phase,
        completedBytes: shownBytes,
        totalBytes: isKnown ? Math.max(totalBytes, shownBytes) : undefined,
        items: { copied, total },
        ...(byItems && { byItems }),
        ...(topIdentity && { item: hex(topIdentity) }),
      });
    }

    const counts = (): FolderCounts => ({
      copied,
      total: isCountUnknown ? undefined : Math.max(totalItems, copied),
      special,
      failures,
      missing,
      item: topIdentity && hex(topIdentity),
    });

    const end = (result: FolderCopyResult): FolderCopyResult => isFolderMade
      ? {
        ...result,
        folder: { ...counts(), ...(result.kind === "failed" && notKept.size > 0 && { isNotKept: true as const }) },
        committedBytes: writtenBytes,
      }
      : result;

    function stopIfAsked() {
      if (signal.aborted) throw new Halt({ kind: "canceled" });
    }

    function lose(path: readonly Buffer[], reason: string) {
      failures++;
      for (let depth = 0; depth < path.length; depth++) lacking.add(pathKey(path.slice(0, depth)));
      if (missing.length < MISSING_AT_MOST) missing.push({ path: path.map(nameKey).join("/"), reason });
    }

    // One item's failure at the destination, unless it ends the whole copy.
    function loseAtDestination(path: readonly Buffer[], code: string) {
      if (code === "ENOSPC" || code === "EDQUOT") throw new Halt({ kind: "noSpace", side: "to" });
      if (ENDS_THE_COPY.has(code)) throw new Halt({ kind: "failed", side: "to", code });
      lose(path, code);
    }

    async function names(path: string) {
      const found = await readdir(path, { encoding: "buffer" });
      return found.sort(Buffer.compare);
    }

    async function look(folder: Folder, path: string, part: readonly Buffer[]): Promise<Entry[]> {
      const { entries } = await ops.identifyEntries(folder, part);
      return Promise.all(part.map(async (name, index): Promise<Entry> => {
        const found = entries[index]!;
        if (found.kind !== "identified") {
          return {
            name,
            problem: found.kind === "failed" ? found.code : found.kind === "unavailable" ? found.reason : found.kind,
          };
        }
        try {
          return { name, identity: found.identity, facts: await lstat(below(path, name), { bigint: true }) };
        } catch (error) {
          return { name, identity: found.identity, problem: codeOf(error) === "ENOENT" ? "missing" : codeOf(error) };
        }
      }));
    }

    // Opening follows a link that stays inside, so what was opened is
    // compared with what had the name.
    async function openChild(parent: Folder, name: Buffer, identity: Uint8Array | undefined) {
      const opened = await ops.openFolder(parent, name);
      if (opened.kind !== "opened") {
        const reason = opened.kind === "failed" ? opened.code : opened.kind === "outside" ? "otherMount" : "changed";
        return { problem: opened.kind === "missing" ? "missing" : reason };
      }
      const { directory } = await ops.identifyEntries(opened.folder, []);
      if (directory.kind !== "identified" || (identity && Buffer.compare(directory.identity, identity) !== 0)) {
        await opened.folder.close();
        return { problem: "changed" };
      }
      return { folder: opened.folder, identity: directory.identity };
    }

    // The count for the progress: names and sizes only, nothing is made.
    async function count(folder: Folder, relative: readonly Buffer[]): Promise<void> {
      await within(folder, async path => {
        let found: Buffer[];
        try {
          found = await names(path);
        } catch {
          isCountUnknown = true;
          return;
        }
        counted.set(pathKey(relative), pack(found.map(name => name.toString("latin1"))));
        for (let offset = 0; offset < found.length; offset += BATCH) {
          stopIfAsked();
          const part = found.slice(offset, offset + BATCH);
          const facts = await Promise.all(part.map(name => lstat(below(path, name), { bigint: true }).catch(() => undefined)));
          for (const [index, name] of part.entries()) {
            const fact = facts[index];
            if (!fact) {
              isCountUnknown = true;
            } else if (!fact.isDirectory()) {
              totalItems++;
              if (fact.isFile()) totalBytes += Number(fact.size);
            } else if (relative.length + 1 < MAX_DEPTH) {
              const child = await openChild(folder, name, undefined);
              if (!child.folder) {
                isCountUnknown = true;
                continue;
              }
              try {
                if (isLater(hex(child.identity))) continue;
                if (beingMade.has(hex(child.identity))) isCountUnknown = true;
                else await count(child.folder, [...relative, name]);
              } finally {
                await child.folder.close();
              }
            } else {
              isCountUnknown = true;
            }
          }
          report();
        }
      });
    }

    async function copyFile(source: Folder, target: Folder, entry: Entry, path: readonly Buffer[]) {
      const size = Number(entry.facts!.size);
      const result = await ops.copyWithoutReplacing(
        { directory: source, name: entry.name }, { directory: target, name: entry.name },
        {
          item: entry.identity, signal,
          onProgress: ({ completedBytes }) => {
            shownBytes = Math.max(shownBytes, writtenBytes + completedBytes);
            report();
          },
        },
      );
      switch (result.kind) {
        case "copied": break;
        case "canceled": throw new Halt({ kind: "canceled" });
        case "noSpace": throw new Halt({ kind: "noSpace", side: "to" });
        case "failed":
          if (result.side === "to") loseAtDestination(path, result.code);
          else lose(path, result.code);
          return;
        case "invalidName": return lose(path, "invalidName");
        case "otherItem":
        case "notRegular":
        case "sourceChanged": return lose(path, "changed");
        default: return lose(path, result.kind);
      }
      for (const lost of result.notKept) notKept.add(lost);
      if (result.isShared) {
        // Shared data is not written, so the bytes no longer say how far the copy is (D518).
        sharedFrom ??= { copied, fraction: totalBytes > 0 ? Math.min(shownBytes / totalBytes, 1) : 0 };
        totalBytes -= size;
      } else {
        writtenBytes += result.completedBytes;
        shownBytes = Math.max(shownBytes, writtenBytes);
      }
      copied++;
      report();
    }

    async function copyLink(sourcePath: string, source: Folder, targetPath: string, entry: Entry, path: readonly Buffer[]) {
      let text: Buffer;
      try {
        text = await readlink(below(sourcePath, entry.name), { encoding: "buffer" });
      } catch (error) {
        return lose(path, codeOf(error));
      }
      const { entries: [now] } = await ops.identifyEntries(source, [entry.name]);
      if (now?.kind !== "identified" || Buffer.compare(now.identity, entry.identity!) !== 0) return lose(path, "changed");
      const at = below(targetPath, entry.name);
      try {
        await symlink(text, at);
      } catch (error) {
        return loseAtDestination(path, codeOf(error));
      }
      // As exact as Node can set it; `lutimes` changes the link, never what it leads to.
      await lutimes(at, seconds(entry.facts!.atimeNs), seconds(entry.facts!.mtimeNs)).catch(() => {});
      copied++;
      report();
    }

    // Fills `target`, which was made for `source`, whose names are `found`.
    async function fill(
      source: Folder, target: Folder, found: readonly Buffer[], relative: readonly Buffer[],
    ): Promise<void> {
      const here = pathKey(relative);
      // Counted at the start and gone now: the copy cannot have it. An empty folder that went
      // took nothing with it.
      const listed = new Set(found.map(name => name.toString("latin1")));
      for (const name of unpack(counted.get(here) ?? Buffer.alloc(0))) {
        const path = [...relative, Buffer.from(name, "latin1")];
        if (!listed.has(name) && counted.get(pathKey(path))?.length !== 0) lose(path, "missing");
      }
      await within(source, sourcePath => within(target, async targetPath => {
        for (let offset = 0; offset < found.length; offset += BATCH) {
          stopIfAsked();
          for (const entry of await look(source, sourcePath, found.slice(offset, offset + BATCH))) {
            stopIfAsked();
            const path = [...relative, entry.name];
            const { facts, identity } = entry;
            // An empty folder that went before its turn took nothing with it.
            if (entry.problem === "missing" && counted.get(pathKey(path))?.length === 0) continue;
            if (entry.problem || !facts || !identity) {
              lose(path, entry.problem ?? "missing");
              continue;
            }
            const key = hex(identity);
            if (made.has(key)) throw new Halt({ kind: "intoItself" });
            if (isLater(key)) {
              continue;
            } else if (beingMade.has(key)) {
              lose(path, "EBUSY");
            } else if (facts.isDirectory()) {
              await copyChild(source, target, entry, path);
            } else if (facts.isFile()) {
              await copyFile(source, target, entry, path);
            } else if (facts.isSymbolicLink()) {
              await copyLink(sourcePath, source, targetPath, entry, path);
            } else {
              special++;
              lose(path, "special");
            }
          }
        }
      }));
    }

    async function keepAttributes(source: Folder, folder: Folder) {
      const result = await ops.copyAttributes(source, folder);
      const lost: readonly NotKept[] = result.kind === "copied" ? result.notKept : ["attributes", "accessList"];
      for (const kind of lost) notKept.add(kind);
    }

    // Permissions and dates come last: a folder that may not be written is filled first, and what
    // is put in it would change its date. One that would not let its owner do everything, a read-only
    // one above all, waits until the whole copy is there: what a stop or a crash leaves behind must
    // be something the person can open and delete.
    async function keepFacts(source: Folder, folder: Folder, facts: BigIntStats, waiting: Later) {
      if ((facts.mode & 0o700n) === 0o700n) await keepAttributes(source, folder);
      else later.push(waiting);
      await changeTimes(folder.fd, seconds(facts.atimeNs), seconds(facts.mtimeNs)).catch(() => {});
    }

    // The folder at `path` below `top`, if it is still that one.
    async function openAt(top: Folder, path: readonly Buffer[], identity: Uint8Array) {
      let folder = top;
      for (const [index, name] of path.entries()) {
        const child = await openChild(folder, name, index === path.length - 1 ? identity : undefined);
        if (folder !== top) await folder.close();
        if (!child.folder) return undefined;
        folder = child.folder;
      }
      return folder;
    }

    function loseKept() {
      notKept.add("attributes").add("accessList");
    }

    // A folder that lacks something stays as its owner can complete it, and that is said. So is what
    // Stop leaves undone, and a folder whose original was moved or removed since it was read.
    async function keepWaiting(source: Folder, target: Folder) {
      for (const { path, source: from, made: identity } of later) {
        if (signal.aborted) return loseKept();
        if (lacking.has(pathKey(path))) {
          loseKept();
          continue;
        }
        const folder = await openAt(target, path, identity);
        // The copy's own folder was moved since it was filled.
        if (!folder) {
          isMoved = true;
          loseKept();
          continue;
        }
        let original: Folder | undefined;
        try {
          original = await openAt(source, path, from);
          if (!original) {
            loseKept();
            continue;
          }
          await keepAttributes(original, folder);
          await keep(folder);
        } finally {
          if (path.length) await Promise.allSettled([original?.close(), folder.close()]);
        }
      }
    }

    async function copyChild(source: Folder, target: Folder, entry: Entry, path: readonly Buffer[]) {
      if (path.length >= MAX_DEPTH) {
        lose(path, "tooDeep");
        return;
      }
      const child = await openChild(source, entry.name, entry.identity);
      if (!child.folder) {
        if (child.problem !== "missing" || counted.get(pathKey(path))?.length !== 0) lose(path, child.problem);
        return;
      }
      try {
        // Listed before anything is made, so that a folder that cannot be
        // read does not arrive as an empty one.
        let found: Buffer[];
        try {
          found = await within(child.folder, names);
        } catch (error) {
          if (error instanceof Halt) throw error;
          lose(path, codeOf(error));
          return;
        }
        const result = await ops.createFolder(target, entry.name, { mode: 0o700 });
        if (result.kind === "noSpace") throw new Halt({ kind: "noSpace", side: "to" });
        if (result.kind !== "created") {
          if (result.kind === "failed") loseAtDestination(path, result.code);
          else lose(path, result.kind === "exists" ? "EEXIST" : result.kind);
          return;
        }
        const { folder } = result;
        try {
          const identity = await remember(folder);
          await fill(child.folder, folder, found, path);
          await keepFacts(child.folder, folder, entry.facts!, { path, source: child.identity, made: identity });
          await keep(folder);
          // Moved while it was being filled: what went into it went with it.
          const { entries: [there] } = await ops.identifyEntries(target, [entry.name]);
          if (there?.kind !== "identified" || Buffer.compare(there.identity, identity) !== 0) isMoved = true;
        } finally {
          await folder.close();
        }
      } finally {
        await child.folder.close();
      }
    }

    // A disk that does not take a folder's entries does not have the copy.
    async function keep(folder: { readonly fd: number }) {
      try {
        await flush(folder.fd);
      } catch (error) {
        throw new Halt({ kind: "failed", side: "to", code: codeOf(error) });
      }
    }

    // Every folder made is remembered until the copy ends, closed ones too (T1175).
    async function remember(folder: Folder) {
      const { directory } = await ops.identifyEntries(folder, []);
      if (directory.kind !== "identified" || !directory.identity.length) {
        throw new Halt({ kind: "failed", side: "to" });
      }
      const key = hex(directory.identity);
      made.add(key);
      beingMade.add(key);
      return directory.identity;
    }

    // Up from the destination, by what each ".." is and never by a path's text.
    async function isInside(folder: BigIntStats) {
      let up = `/proc/self/fd/${to.fd}`;
      let last: BigIntStats | undefined;
      while (true) {
        const here = await stat(up, { bigint: true });
        if (here.dev === folder.dev && here.ino === folder.ino) return true;
        if (last && here.dev === last.dev && here.ino === last.ino) return false;
        last = here;
        up += "/..";
      }
    }

    let source: Folder | undefined;
    let target: Folder | undefined;
    try {
      stopIfAsked();
      const { entries: [chosen] } = await ops.identifyEntries(from, [sourceName]);
      if (chosen?.kind === "missing") return { kind: "missing" };
      if (chosen?.kind !== "identified" || Buffer.compare(chosen.identity, item) !== 0) return { kind: "otherItem" };
      const facts = await lstat(below(`/proc/self/fd/${from.fd}`, sourceName), { bigint: true });
      if (!facts.isDirectory()) return { kind: "notRegular" };
      if (beingMade.has(hex(item))) return { kind: "failed", side: "from", code: "EBUSY" };

      const destination = await ops.identifyEntries(to, [copyName]);
      if (destination.directory.kind !== "identified") return { kind: "unsupported" };
      // Said before the count, which can take a while.
      if (destination.entries[0]?.kind !== "missing") return { kind: "exists", isFolder: true };
      if (await isInside(facts)) return { kind: "intoItself" };

      const opened = await openChild(from as Folder, sourceName, item);
      if (!opened.folder) return { kind: "otherItem" };
      source = opened.folder;
      report(true);
      await count(source, []);
      stopIfAsked();

      const found = await within(source, names);
      const result = await ops.createFolder(to, copyName, { mode: 0o700 });
      switch (result.kind) {
        case "created": break;
        case "exists": return { kind: "exists", isFolder: true };
        case "unsupported": return { kind: "unsupported" };
        case "noSpace": return { kind: "noSpace", side: "to" };
        case "invalidName": return { kind: "invalidName", name: "to" };
        case "failed": return { kind: "failed", side: "to", code: result.code };
        case "unproven":
          isFolderMade = true;
          return end({ kind: "failed", side: "to" });
      }
      target = result.folder;
      isFolderMade = true;
      phase = "copying";
      topIdentity = await remember(target);
      report(true);
      await fill(source, target, found, []);
      await keepFacts(source, target, facts, { path: [], source: item, made: topIdentity });

      stopIfAsked();
      phase = "finalizing";
      report(true);
      await keepWaiting(source, target).catch(error => {
        loseKept();
        throw error;
      });
      // The new folder's own entries, then its name in the folder it is in.
      await keep(target);
      await keep(to);
      if (failures) return end({ kind: "failed" });

      // The copy is whole. Whether it is still under its name is another matter.
      const { entries: [named] } = await ops.identifyEntries(to, [copyName]);
      const isThere = named?.kind === "identified" && Buffer.compare(named.identity, topIdentity) === 0;
      return {
        kind: "copied",
        completedBytes: writtenBytes,
        isShared: !!sharedFrom && !writtenBytes,
        ...((!isThere || isMoved) && { isFolderUnverified: true }),
        ...(notKept.size && { notKept: Array.from(notKept) }),
        folder: counts(),
      };
    } catch (error) {
      if (error instanceof Halt) return end(error.result);
      // Kit rejects with the signal's reason, and for nothing else of the system's.
      if (signal.aborted) return end({ kind: "canceled" });
      return end({ kind: "failed", code: codeOf(error) });
    } finally {
      for (const key of made) beingMade.delete(key);
      await Promise.allSettled([source?.close(), target?.close()]);
    }
  };
}
