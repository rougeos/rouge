// Copying a regular file into an open directory only if its name is free there (README.md).
// The operation is the framework's core's (crates/core/src/fs/copy.rs), run by the native module on a
// thread of its own.
import { getSystemErrorName } from "node:util";
import { loadHost, type NativeCopyControl } from "@rouge-kit/react/platform";
import { directoryDescriptor, meantItem, nameBytes, type ItemOptions } from "./entry.ts";
import type { OpenFile } from "./openFile.ts";
import type { Entry } from "./moveWithoutReplacing.ts";
import type { NotKept } from "./notKept.ts";

/** Where a copy that writes is. */
export interface CopyProgress {
  /** `finalizing`: all is written, and the disk is waited for. The file has no name yet. */
  readonly phase: "copying" | "finalizing";
  /** What reached the disk; on macOS, and in a container's own layers, what was written. */
  readonly completedBytes: number;
  /** The size of the file when it was opened. */
  readonly totalBytes: number;
}

export interface CopyOptions extends ItemOptions {
  /** Stops the copy. The result tells how it ended: one that has its name already is `copied`. */
  readonly signal?: AbortSignal;
  /** At most every 100 ms, and at each phase. A copy that is made gives `copying` at 0 bytes, its
   *  last count, then `finalizing`; one that shares its data gives nothing. */
  readonly onProgress?: (progress: CopyProgress) => void;
}

/** How a copy ended. After anything but `copied`, there is nothing new at the destination. */
export type CopyResult =
  /** `isShared`: the two files share their data on the disk until one is changed, so nothing was
   *  written and `completedBytes` is 0. `notKept` is what the file had that the copy does not: empty
   *  when all came. */
  | { readonly kind: "copied"; readonly completedBytes: number; readonly isShared: boolean; readonly notKept: readonly NotKept[] }
  /** The destination has an item of that name. `sizes`, in bytes, are those of the first look; there
   *  are none if that item is not a regular file, or came while the file was copied. */
  | { readonly kind: "exists"; readonly sizes?: { readonly incoming: number; readonly existing: number } }
  /** The source has no entry of that name. */
  | { readonly kind: "missing" }
  /** The entry is a folder, a link, a pipe, a device. */
  | { readonly kind: "notRegular" }
  /** The file of that name is not `item`, or nothing proves that it is. */
  | { readonly kind: "otherItem" }
  /** The source changed while it was read. */
  | { readonly kind: "sourceChanged" }
  | { readonly kind: "canceled" }
  /** This file system cannot promise a name that does not replace: nothing was copied. */
  | { readonly kind: "unsupported" }
  /** The destination's volume, or the person's share of it, is full. */
  | { readonly kind: "noSpace"; readonly side: "to" }
  /** The name in the source (`from`) or in the destination (`to`) is not one entry's name: refused
   *  before any call. With `reason`, the name is one that the disk does not take. */
  | { readonly kind: "invalidName"; readonly name: "from" | "to"; readonly reason?: "fileSystem" }
  /** The system refused for another reason: its code, such as `EACCES` or `EIO`, about the source
   *  (`from`) or the destination (`to`). */
  | { readonly kind: "failed"; readonly code: string; readonly side: "from" | "to" };

const PROGRESS_MS = 100;

/**
 * Copies the regular file `from` to `to`, only if the destination has no entry of that name. Until
 * the copy is whole and on the disk, nothing has the name. The source is only read. Given `item`,
 * another file is not copied: the one compared is the one read.
 *
 * `from` is an entry of an open directory, or a file that is open for reading already, as
 * `openRegularFile` gives: then no name is looked up, the file may have lost its own since, and its
 * reading position is neither used nor moved.
 *
 * Directories and the file may be closed as soon as this returns its promise. Rejects only for a
 * mistake in the caller's code (an argument of another type) or a native module that is missing or
 * older than this package.
 */
export async function copyWithoutReplacing(from: Entry | OpenFile, to: Entry, options: CopyOptions = {}): Promise<CopyResult> {
  // No `await` before the native call: it duplicates the descriptors, which the caller may close
  // as soon as it has the promise.
  const file = "fd" in from ? openDescriptor(from) : undefined;
  const entry = "fd" in from ? undefined : { directory: directoryDescriptor(from.directory, "copyWithoutReplacing"), name: from.name };
  const toDirectory = directoryDescriptor(to.directory, "copyWithoutReplacing");
  const item = meantItem(options, "copyWithoutReplacing");
  const fromName = entry && nameBytes(entry.name, "copyWithoutReplacing");
  if (entry && !fromName) {
    return { kind: "invalidName", name: "from" };
  }
  const toName = nameBytes(to.name, "copyWithoutReplacing");
  if (!toName) {
    return { kind: "invalidName", name: "to" };
  }
  const host = loadHost();
  if (!(entry ? host.copyWithoutReplacing : host.copyOpenFileWithoutReplacing) || !host.NativeCopyControl) {
    throw new Error("copyWithoutReplacing: the native module is older than @rouge-kit/fs; build it again");
  }
  const { signal, onProgress } = options;
  if (signal?.aborted) {
    return { kind: "canceled" };
  }
  const control = new host.NativeCopyControl();
  const reporter = onProgress && reportProgress(control, onProgress);
  const cancel = () => control.cancel();
  signal?.addEventListener("abort", cancel);
  try {
    const answer = await (entry
      ? host.copyWithoutReplacing!(entry.directory, fromName!, item.identity, toDirectory, toName, control, item.hold, item.index)
      : host.copyOpenFileWithoutReplacing!(file!, item.identity, toDirectory, toName, control, item.hold, item.index));
    switch (answer.kind) {
      case "copied":
        if (!answer.isShared) {
          reporter?.finish();
        }
        return { kind: answer.kind, completedBytes: answer.completedBytes, isShared: answer.isShared, notKept: answer.notKept };
      case "exists": {
        const { incoming, existing } = answer;
        return { kind: answer.kind, ...(incoming !== undefined && existing !== undefined && { sizes: { incoming, existing } }) };
      }
      case "noSpace":
        return { kind: answer.kind, side: "to" };
      case "invalidName":
        return { kind: answer.kind, name: answer.name, ...(answer.reason && { reason: answer.reason }) };
      case "failed":
        return { kind: answer.kind, code: getSystemErrorName(-answer.errno), side: answer.side };
      default:
        return { kind: answer.kind };
    }
  } finally {
    reporter?.stop();
    signal?.removeEventListener("abort", cancel);
  }
}

/** The descriptor of a file the app opened. */
function openDescriptor({ fd }: OpenFile): number {
  // As for a directory: the native module would read another number as some descriptor.
  if (!Number.isInteger(fd) || (fd | 0) !== fd) {
    throw new TypeError("copyWithoutReplacing: expected an open file (a FileHandle or the file from openRegularFile)");
  }
  return fd;
}

/** Reads the copy's count on a timer: a thread that is busy reads it less often, and the copy waits
 *  for nobody. */
function reportProgress(control: NativeCopyControl, onProgress: (progress: CopyProgress) => void) {
  let last: CopyProgress | undefined;
  const give = (phase: CopyProgress["phase"], completedBytes: number, totalBytes: number) => {
    if (last?.phase === phase && last.completedBytes === completedBytes) {
      return;
    }
    last = { phase, completedBytes, totalBytes };
    try {
      onProgress(last);
    } catch (error) {
      // A mistake in the listener is the app's, as in any event's: it does not change how the copy ends.
      process.nextTick(() => {
        throw error;
      });
    }
  };
  // Each step that the timer was too slow for is given all the same.
  const read = () => {
    const { phase, completedBytes, totalBytes } = control.progress();
    if (phase === "preparing" || last?.phase === "finalizing") {
      return;
    }
    if (!last) {
      give("copying", 0, totalBytes);
    }
    give("copying", completedBytes, totalBytes);
    if (phase === "finalizing") {
      give("finalizing", completedBytes, totalBytes);
    }
  };
  const timer = setInterval(read, PROGRESS_MS);
  return { finish: read, stop: () => clearInterval(timer) };
}
