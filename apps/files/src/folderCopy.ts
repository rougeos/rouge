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
import { futimes, type BigIntStats } from "node:fs";
import { lstat, lutimes, readdir, readlink, stat, symlink } from "node:fs/promises";
import { promisify } from "node:util";
import {
  copyWithoutReplacing, createFolder, identifyEntries, openFolder, type Folder, type OpenDirectory,
} from "@rouge-kit/fs";
import { nameKey } from "./byteNames.ts";
import { copyAttributes, type NotKept } from "./copyAttributes.ts";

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

class Halt {
  readonly result: FolderCopyResult;
  constructor(result: FolderCopyResult) {
    this.result = result;
  }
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
    // By the folder's path below the top. `counted` is what the first walk
    // saw, `arrived` what was made: name, identity, and whether a folder.
    const counted = new Map<string, Buffer>();
    const arrived = new Map<string, Buffer>();
    const missing: { path: string; reason: string }[] = [];
    let failures = 0;
    const notKept = new Set<NotKept>();
    let special = 0;
    let copied = 0;
    let isShared = false;
    let isCountUnknown = false;
    let totalItems = 0;
    let totalBytes = 0;
    let writtenBytes = 0;
    let shownBytes = 0;
    let phase: FolderCopyProgress["phase"] = "discovering";
    let reportedAt = -Infinity;
    let topIdentity: Uint8Array | undefined;
    let isFolderMade = false;

    function report(force = false) {
      const now = performance.now();
      if (!onProgress || signal.aborted || (!force && now - reportedAt < PROGRESS_MS)) return;
      reportedAt = now;
      const isKnown = phase !== "discovering" && !isCountUnknown;
      onProgress({
        phase,
        completedBytes: shownBytes,
        totalBytes: isKnown ? Math.max(totalBytes, shownBytes) : undefined,
        items: {
          copied,
          total: isCountUnknown ? undefined : phase === "discovering" ? totalItems : Math.max(totalItems, copied),
        },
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
      ? { ...result, folder: counts(), committedBytes: writtenBytes }
      : result;

    function stopIfAsked() {
      if (signal.aborted) throw new Halt({ kind: "canceled" });
    }

    function lose(path: readonly Buffer[], reason: string) {
      failures++;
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
      // A copied file says the same of itself, once Kit does (T3079).
      for (const lost of (result as { readonly notKept?: readonly NotKept[] }).notKept ?? []) notKept.add(lost);
      if (result.isShared) {
        isShared = true;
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
      const done: string[] = [];
      // Counted at the start and gone now: the copy cannot have it.
      const listed = new Set(found.map(name => name.toString("latin1")));
      for (const name of unpack(counted.get(here) ?? Buffer.alloc(0))) {
        if (!listed.has(name)) lose([...relative, Buffer.from(name, "latin1")], "missing");
      }
      counted.delete(here);
      await within(source, sourcePath => within(target, async targetPath => {
        for (let offset = 0; offset < found.length; offset += BATCH) {
          stopIfAsked();
          for (const entry of await look(source, sourcePath, found.slice(offset, offset + BATCH))) {
            stopIfAsked();
            const path = [...relative, entry.name];
            const { facts, identity } = entry;
            if (entry.problem || !facts || !identity) {
              lose(path, entry.problem ?? "missing");
              continue;
            }
            const key = hex(identity);
            if (made.has(key)) throw new Halt({ kind: "intoItself" });
            const name = entry.name.toString("latin1");
            const before = copied;
            if (beingMade.has(key)) {
              lose(path, "EBUSY");
            } else if (facts.isDirectory()) {
              const identityMade = await copyChild(source, target, entry, path);
              if (identityMade) done.push(name, hex(identityMade), "d");
              continue;
            } else if (facts.isFile()) {
              await copyFile(source, target, entry, path);
            } else if (facts.isSymbolicLink()) {
              await copyLink(sourcePath, source, targetPath, entry, path);
            } else {
              special++;
              lose(path, "special");
              continue;
            }
            if (copied === before) continue;
            const { entries: [after] } = await ops.identifyEntries(target, [entry.name]);
            if (after?.kind === "identified") done.push(name, hex(after.identity), "f");
            else lose(path, "changed");
          }
        }
      }));
      arrived.set(here, pack(done));
    }

    // Permissions and dates come last: a folder that may not be written is
    // filled first, and what is put in it would change its date.
    async function keepFacts(source: Folder, folder: Folder, facts: BigIntStats) {
      for (const lost of (await ops.copyAttributes(source, folder)).notKept) notKept.add(lost);
      await changeTimes(folder.fd, seconds(facts.atimeNs), seconds(facts.mtimeNs)).catch(() => {});
    }

    async function copyChild(source: Folder, target: Folder, entry: Entry, path: readonly Buffer[]) {
      if (path.length >= MAX_DEPTH) {
        lose(path, "tooDeep");
        return;
      }
      const child = await openChild(source, entry.name, entry.identity);
      if (!child.folder) {
        lose(path, child.problem);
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
          await keepFacts(child.folder, folder, entry.facts!);
          return identity;
        } finally {
          await folder.close();
        }
      } finally {
        await child.folder.close();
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

    // The second walk, over the destination: what was made is still there.
    // A folder has its final name from the start, so only this says that the
    // copy is whole (T1237). It reads names and identities, and no content.
    async function verify(folder: Folder, relative: readonly Buffer[]): Promise<void> {
      const done = unpack(arrived.get(pathKey(relative)) ?? Buffer.alloc(0));
      for (let offset = 0; offset < done.length; offset += BATCH * 3) {
        stopIfAsked();
        const part = done.slice(offset, offset + BATCH * 3);
        const names = part.filter((_, index) => index % 3 === 0).map(name => Buffer.from(name, "latin1"));
        const { entries } = await ops.identifyEntries(folder, names);
        for (const [index, name] of names.entries()) {
          const found = entries[index];
          const path = [...relative, name];
          const identity = Buffer.from(part[index * 3 + 1]!, "hex");
          if (found?.kind !== "identified" || Buffer.compare(found.identity, identity) !== 0) {
            lose(path, found?.kind === "missing" ? "missing" : "changed");
          } else if (part[index * 3 + 2] === "d") {
            const child = await openChild(folder, name, identity);
            if (!child.folder) {
              lose(path, child.problem);
              continue;
            }
            try {
              await verify(child.folder, path);
            } finally {
              await child.folder.close();
            }
          }
        }
      }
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
      await keepFacts(source, target, facts);

      stopIfAsked();
      phase = "finalizing";
      report(true);
      if (!failures) await verify(target, []);
      if (failures) return end({ kind: "failed" });

      // The copy is whole. Whether it is still under its name is another matter.
      const { entries: [named] } = await ops.identifyEntries(to, [copyName]);
      const isThere = named?.kind === "identified" && Buffer.compare(named.identity, topIdentity) === 0;
      return {
        kind: "copied",
        completedBytes: writtenBytes,
        isShared: isShared && !writtenBytes,
        ...(!isThere && { isFolderUnverified: true }),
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
