// One transfer attempt. The queue validates Files-relative keys and keeps the
// original selection across waits, retries and a change of target name.
import type { FileHandle } from "node:fs/promises";
import { copyWithoutReplacing, identifyEntries, moveWithoutReplacing, type Entry } from "@rouge-kit/fs";
import { nameBytes } from "./byteNames.ts";
import { flush, folderCopier } from "./folderCopy.ts";
import type { TransferProducer, TransferResult } from "./transferQueue.ts";

// One per Files session. Reserve the entry, so separate hard links remain
// independent and a replacement cannot start a second move at the same name.
export function sourceMoves() {
  const active = new Set<string>();
  return async function moveSource<T>(parent: Uint8Array, name: string, run: () => Promise<T>) {
    const key = Buffer.from(parent).toString("hex") + "/" + name;
    if (active.has(key)) return { kind: "failed", code: "EBUSY" } as const;
    active.add(key);
    try {
      return await run();
    } finally {
      active.delete(key);
    }
  };
}

export function transferProducer(
  pin: (path: string) => Promise<FileHandle>,
  refresh: (path: string, key: string | undefined, destination: string, name: string) => Promise<void>,
  moveSource: ReturnType<typeof sourceMoves>,
  currentStamp: (path: string, pinned: FileHandle) => Promise<string | undefined>,
): TransferProducer {
  const copyFolder = folderCopier();
  return async (request, { binding, signal, onProgress }) => {
    if ((request.operation !== "copy" && request.operation !== "move") || !binding.item.length) return { kind: "unsupported" };
    if (signal.aborted) return { kind: "canceled" };

    const { source, destination, name, targetName } = request;
    let from: FileHandle | undefined;
    let to: FileHandle | undefined;
    try {
      try {
        from = await pin(source);
        if (signal.aborted) return { kind: "canceled" };
        to = await pin(destination);
      } catch (error) {
        if (signal.aborted) return { kind: "canceled" };
        return { kind: "failed", side: from ? "to" : "from", code: (error as NodeJS.ErrnoException).code };
      }

      // Compare the same open parents that Kit will use. A listing may
      // have gone cold while this job was waiting for a slot.
      const [origin, target] = await Promise.all([identifyEntries(from, []), identifyEntries(to, [])]);
      if (signal.aborted) return { kind: "canceled" };
      for (const [side, { directory }, expected] of [
        ["from", origin, binding.sourceParent], ["to", target, binding.destinationParent],
      ] as const) {
        if (directory.kind === "failed") return { kind: "failed", side, code: directory.code };
        if (directory.kind !== "identified" || !directory.identity.length) return { kind: "unsupported" };
        if (Buffer.compare(directory.identity, expected) !== 0) return { kind: "failed", side, code: "ESTALE" };
      }

      const originEntry = { directory: from, name: name.startsWith("\0") ? nameBytes(name) : name };
      const targetEntry = { directory: to, name: targetName.startsWith("\0") ? nameBytes(targetName) : targetName };
      const item = binding.item;
      let result: TransferResult;
      if (request.operation === "move") {
        const move = await moveSource(binding.sourceParent, name, () =>
          moveWithoutReplacing(originEntry, targetEntry, { item }));
        if (move.kind !== "moved") return move;

        result = { kind: "moved", destinationStatus: await movedItem(targetEntry, item) };
      } else {
        result = await copyWithoutReplacing(originEntry, targetEntry, { item, signal, onProgress });
        // A folder is the one item that is not a regular file and can be copied.
        if (result.kind === "notRegular") {
          result = await copyFolder(from, originEntry.name, to, targetEntry.name, { item, signal, onProgress });
        }
        if (result.kind !== "copied") {
          // What a stopped or incomplete folder copy made is there to be seen.
          if ("folder" in result) void refresh(destination, undefined, destination, targetName).catch(() => {});
          return result;
        }
      }
      // A copied file's name goes to the disk before it is called copied; a folder's went already.
      if (result.kind === "copied" && !result.folder && !await flush(to.fd).then(() => true, () => false)) {
        result = { ...result, isFolderUnverified: true };
      }
      // The pin follows a relocated folder. For a copy we can check the
      // folder alone, since Kit does not return the new file's identity.
      if ((result.kind === "copied" || result.destinationStatus === "confirmed")
        && !await currentStamp(destination, to).catch(() => undefined)) {
        result = result.kind === "copied"
          ? { ...result, isFolderUnverified: true }
          : { kind: "moved", destinationStatus: "unverified" };
      }
      // A busy folder can keep superseding its read. Schedule invalidation
      // before releasing the pins, without holding a worker until it settles.
      void Promise.resolve().then(() => result.kind === "moved"
        ? refresh(source, name, destination, targetName)
        : refresh(destination, undefined, destination, targetName)
      ).catch(() => {
        // A failed refresh must never turn a published operation into a retry.
      });
      return result;
    } finally {
      // Closing one read-only pin must not hide a result or leak the other.
      await Promise.allSettled([from?.close(), to?.close()]);
    }
  };
}

// Kit compares the source immediately before rename, in a separate
// system call. After success, check the new name on the same pin.
// Even a failed check means the move completed. Never retry or undo it.
export async function movedItem(entry: Entry, item: Uint8Array, identify = identifyEntries) {
  try {
    const { entries: [found] } = await identify(entry.directory, [entry.name]);
    if (found?.kind === "missing") return "changed";
    if (found?.kind === "identified" && found.identity.length) {
      return Buffer.compare(found.identity, item) === 0 ? "confirmed" : "changed";
    }
  } catch {
    // No evidence about the destination.
  }
  return "unverified";
}
