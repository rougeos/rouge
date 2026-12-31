// Removing one confirmed item from the Trash for good (README.md). The operation is the framework's
// core's (crates/core/src/fs/remove.rs), run by the native module on a thread of its own.
import { getSystemErrorName, types } from "node:util";
import { loadHost, type NativeRemoveControl } from "@rouge-kit/react/platform";
import { directoryDescriptor, nameBytes, type EntryName, type OpenDirectory } from "./entry.ts";

/** How far the removal of one item is, in entries: the item itself and, of a folder, all in it. */
export interface RemoveProgress {
  readonly removed: number;
  /** Listed so far; it grows while a folder is read, before anything is removed. */
  readonly listed: number;
}

export interface RemoveOptions {
  /** The item's identity, as `identifyEntries` gave it for `files` when the person was asked. */
  readonly item: Uint8Array;
  /** The identity of its record, `<name>.trashinfo` in `info`, from the same moment. Left out only
   *  for an item that had none. */
  readonly record?: Uint8Array | undefined;
  /** Stops before the next entry. The result tells what went. */
  readonly signal?: AbortSignal;
  /** At most every 100 ms. */
  readonly onProgress?: (progress: RemoveProgress) => void;
}

/** How it ended. `name` is the item's name in `files` where something of it survives there; without
 *  one, it is still set aside, and `recoverTrashRemovals` brings it back. */
export type RemoveResult =
  /** The item is gone, with its record unless `isRecordLeft`. */
  | { readonly kind: "removed"; readonly entries: number; readonly isRecordLeft: boolean }
  /** The Trash has no item of that name. */
  | { readonly kind: "missing" }
  /** The item or its record is not the confirmed one. Nothing was removed. */
  | { readonly kind: "changed"; readonly name?: Uint8Array }
  /** Some of the item is left, with its record. `kept`: content that was not in it, or not so, when
   *  the removal started. `otherVolume`: something is mounted inside. */
  | {
    readonly kind: "partial";
    readonly name?: Uint8Array;
    readonly removed: number;
    readonly listed: number;
    readonly reason: "kept" | "otherVolume";
  }
  | { readonly kind: "partial"; readonly name?: Uint8Array; readonly removed: number; readonly listed: number; readonly reason: "failed"; readonly code: string }
  /** `signal` stopped it; what had not gone yet is left. */
  | { readonly kind: "stopped"; readonly name?: Uint8Array; readonly removed: number; readonly listed: number }
  /** Nothing was removed. `tooMany`: a folder with more than two million entries. */
  | { readonly kind: "failed"; readonly name?: Uint8Array; readonly reason: "noTrash" | "invalidName" | "otherVolume" | "unsupported" | "tooMany" }
  | { readonly kind: "failed"; readonly name?: Uint8Array; readonly reason: "system"; readonly code: string };

const PROGRESS_MS = 100;

/**
 * Removes the item `name` of the open Trash folder `trash` for good. There is no way back.
 *
 * Only the item with the identity `item` and the record with the identity `record` are touched. Of a
 * folder, only what was in it when the removal started goes: what a program adds, writes to or moves
 * in afterwards stays, and the answer is `partial`. README.md says what cannot be promised.
 *
 * One item a call: Empty Trash is a loop over the items the person was asked about. Linux only.
 *
 * The directory may be closed as soon as this returns its promise. Rejects only for a mistake in the
 * caller's code (an argument of another type) or a native module that is missing or older than this
 * package.
 */
export async function removeFromTrash(trash: OpenDirectory, name: EntryName, options: RemoveOptions): Promise<RemoveResult> {
  // No `await` before the native call: it duplicates the descriptor, which the caller may close
  // as soon as it has the promise.
  const directory = directoryDescriptor(trash, "removeFromTrash");
  const { item, record, signal, onProgress } = options;
  if (!types.isUint8Array(item) || (record !== undefined && !types.isUint8Array(record))) {
    throw new TypeError("removeFromTrash: expected item, and record if there is one, as a Uint8Array");
  }
  const bytes = nameBytes(name, "removeFromTrash");
  if (!bytes) {
    return { kind: "failed", reason: "invalidName" };
  }
  const host = loadHost();
  if (!host.removeFromTrash || !host.NativeRemoveControl) {
    throw new Error("removeFromTrash: the native module is older than @rouge-kit/fs; build it again");
  }
  if (signal?.aborted) {
    return { kind: "stopped", name: bytes, removed: 0, listed: 0 };
  }
  const control = new host.NativeRemoveControl();
  const reporter = onProgress && reportProgress(control, onProgress);
  const cancel = () => control.cancel();
  signal?.addEventListener("abort", cancel);
  try {
    const answer = await host.removeFromTrash(directory, bytes, item, record, control);
    reporter?.read();
    const now = "now" in answer && answer.now ? { name: answer.now } : {};
    switch (answer.kind) {
      case "removed":
        return { kind: answer.kind, entries: answer.entries, isRecordLeft: answer.isRecordLeft };
      case "missing":
        return { kind: answer.kind };
      case "changed":
        return { kind: answer.kind, ...now };
      case "stopped":
        return { kind: answer.kind, ...now, removed: answer.removed, listed: answer.listed };
      case "partial": {
        const counts = { removed: answer.removed, listed: answer.listed };
        return answer.reason === "failed"
          ? { kind: answer.kind, ...now, ...counts, reason: answer.reason, code: getSystemErrorName(-answer.errno) }
          : { kind: answer.kind, ...now, ...counts, reason: answer.reason };
      }
      case "failed":
        return answer.reason === "system"
          ? { kind: answer.kind, ...now, reason: answer.reason, code: getSystemErrorName(-answer.errno) }
          : { kind: answer.kind, ...now, reason: answer.reason };
    }
  } finally {
    reporter?.stop();
    signal?.removeEventListener("abort", cancel);
  }
}

/** Reads the removal's count on a timer, and once at its end. */
function reportProgress(control: NativeRemoveControl, onProgress: (progress: RemoveProgress) => void) {
  let last: RemoveProgress = { removed: 0, listed: 0 };
  const read = () => {
    const { removed, listed } = control.progress();
    if (removed === last.removed && listed === last.listed) {
      return;
    }
    last = { removed, listed };
    try {
      onProgress(last);
    } catch (error) {
      // A mistake in the listener is the app's, as in any event's: it does not change how it ends.
      process.nextTick(() => {
        throw error;
      });
    }
  };
  const timer = setInterval(read, PROGRESS_MS);
  return { read, stop: () => clearInterval(timer) };
}
