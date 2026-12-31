// Removing one confirmed item from the Trash for good (README.md). The operation is the framework's
// core's (crates/core/src/fs/remove.rs), run by the native module on a thread of its own.
import { addAbortListener } from "node:events";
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

/** How it ended. The item never moves: what is left of it is in `files` under `name`, with its
 *  record. */
export type RemoveResult =
  /** The item is gone, with its record unless `isRecordLeft`. */
  | { readonly kind: "removed"; readonly entries: number; readonly isRecordLeft: boolean }
  /** The Trash has no item of that name. */
  | { readonly kind: "missing" }
  /** The item or its record is not the confirmed one. Nothing was removed. */
  | { readonly kind: "changed"; readonly name: Uint8Array }
  /** Some of the item is left. `kept`: content that was not in it, or not so, when the removal
   *  started. `otherVolume`: something is mounted inside. */
  | Left & { readonly kind: "partial"; readonly reason: "kept" | "otherVolume" }
  | Left & { readonly kind: "partial"; readonly reason: "failed"; readonly code: string }
  /** `signal` stopped it; what had not gone yet is left. */
  | Left & { readonly kind: "stopped" }
  /** Nothing was removed. `tooMany`: a folder with more than two million entries. */
  | { readonly kind: "failed"; readonly name?: Uint8Array; readonly reason: "noTrash" | "invalidName" | "otherVolume" | "unsupported" | "tooMany" }
  | { readonly kind: "failed"; readonly name?: Uint8Array; readonly reason: "system"; readonly code: string };

/** What an answer says of an item of which something is left. */
export interface Left {
  readonly name: Uint8Array;
  readonly removed: number;
  readonly listed: number;
  /** The item's record says that something in it may be gone: a removal of it began and did not end
   *  (`isPartial` of `readTrashRecord`). False where nothing is gone, where it has no record, and
   *  where the record could not be written: keep this answer for as long as the person is to be
   *  told, since after a restart nothing says it. What is sure is here: `removed` above 0. */
  readonly isMarked: boolean;
}

const PROGRESS_MS = 100;

/**
 * Removes the item `name` of the open Trash folder `trash` for good. There is no way back.
 *
 * Only the item with the identity `item` and the record with the identity `record` are touched. Of a
 * folder, only what was in it when the removal started goes: what a program adds, writes to or moves
 * in afterwards stays, and the answer is `partial`. README.md says what cannot be promised.
 *
 * One item a call: Empty Trash is a loop over the items the person was asked about. Open `trash`
 * afresh for each call, not one kept from earlier. Linux only.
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
  const control = new host.NativeRemoveControl();
  const reporter = onProgress && reportProgress(control, onProgress);
  const cancel = () => control.cancel();
  // Heard also where an earlier listener of the signal stops the event.
  const listening = signal && addAbortListener(signal, cancel);
  // Already aborted: the item is still compared and its record read, and nothing is removed.
  if (signal?.aborted) {
    cancel();
  }
  try {
    const answer = await host.removeFromTrash(directory, bytes, item, record, control);
    reporter?.read();
    switch (answer.kind) {
      case "removed":
        return { kind: answer.kind, entries: answer.entries, isRecordLeft: answer.isRecordLeft };
      case "missing":
        return { kind: answer.kind };
      case "changed":
        return { kind: answer.kind, name: bytes };
      case "stopped":
        return { kind: answer.kind, name: bytes, removed: answer.removed, listed: answer.listed, isMarked: answer.isMarked };
      case "partial": {
        const left = { name: bytes, removed: answer.removed, listed: answer.listed, isMarked: answer.isMarked };
        return answer.reason === "failed"
          ? { kind: answer.kind, ...left, reason: answer.reason, code: getSystemErrorName(-answer.errno) }
          : { kind: answer.kind, ...left, reason: answer.reason };
      }
      case "failed":
        return answer.reason === "system"
          ? { kind: answer.kind, name: bytes, reason: answer.reason, code: getSystemErrorName(-answer.errno) }
          : { kind: answer.kind, name: bytes, reason: answer.reason };
    }
  } finally {
    // In use until here: a control that is collected stops its removal, and the engine does not
    // promise to keep one that nothing uses.
    control.progress();
    reporter?.stop();
    listening?.[Symbol.dispose]();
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
