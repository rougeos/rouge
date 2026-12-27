// Moving an item of the Trash to a folder only if its name is free there (README.md). The operation
// is the framework's core's (crates/core/src/fs/trash.rs), run by the native module on Node's thread
// pool.
import { getSystemErrorName } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, meantItem, nameBytes, type EntryName, type ItemOptions, type OpenDirectory } from "./entry.ts";
import type { Entry } from "./moveWithoutReplacing.ts";

/** How it ended. After anything but `restored`, the item and its record are still in the Trash. */
export type PutBackResult =
  /** The item is back. `isRecordLeft`: its record could not be removed. There is nothing to try
   *  again. */
  | { readonly kind: "restored"; readonly isRecordLeft: boolean }
  /** The destination has an item of that name: both are as they were. */
  | { readonly kind: "exists" }
  /** The Trash has no item of that name. */
  | { readonly kind: "missing" }
  /** The Trash's item of that name is not `item`, or nothing proves that it is. */
  | { readonly kind: "otherItem" }
  /** The destination and the Trash are not on one volume, or not reached through one mount. */
  | { readonly kind: "otherVolume" }
  /** The item is a folder, and the destination is that folder or inside it. */
  | { readonly kind: "intoItself" }
  /** This file system cannot promise a move that does not replace. */
  | { readonly kind: "unsupported" }
  /** The name in the Trash (`from`) or in the destination (`to`) is not one entry's name: refused
   *  before any call. With `reason`, the name is one that the disk does not take. */
  | { readonly kind: "invalidName"; readonly name: "from" | "to"; readonly reason?: "fileSystem" }
  /** The folder has no `files` and `info` that are the person's own, on its volume. */
  | { readonly kind: "noTrash" }
  /** The system refused for another reason: its code, such as `EACCES`; `ENOENT` where the
   *  destination directory was itself removed. */
  | { readonly kind: "failed"; readonly code: string };

/**
 * Moves the item `name` of the open Trash folder `trash` to `to`, only if the destination has no
 * entry of that name, and removes its record. Given `item`, from the record, another item of that
 * name is not moved, unless it came in the very short time between the comparison and the move:
 * `restored` does not prove which one it was (README.md, "What the two moves promise").
 *
 * Both directories may be closed as soon as this returns its promise. Rejects only for a mistake in
 * the caller's code (an argument of another type) or a native module that is missing or older than
 * this package.
 */
export async function putBack(
  trash: OpenDirectory,
  name: EntryName,
  to: Entry,
  options: ItemOptions = {},
): Promise<PutBackResult> {
  // No `await` before the native call: it duplicates the descriptors, which the caller may close
  // as soon as it has the promise.
  const trashDirectory = directoryDescriptor(trash, "putBack");
  const directory = directoryDescriptor(to.directory, "putBack");
  const item = meantItem(options, "putBack");
  const from = nameBytes(name, "putBack");
  if (!from) {
    return { kind: "invalidName", name: "from" };
  }
  const toName = nameBytes(to.name, "putBack");
  if (!toName) {
    return { kind: "invalidName", name: "to" };
  }
  const host = loadHost();
  if (!host.putBack) {
    throw new Error("putBack: the native module is older than @rouge-kit/fs; build it again");
  }
  const answer = await host.putBack(trashDirectory, from, item.identity, directory, toName, item.hold, item.index);
  switch (answer.kind) {
    case "restored":
      return { kind: answer.kind, isRecordLeft: answer.isRecordLeft };
    case "invalidName":
      return { kind: answer.kind, name: answer.name, ...(answer.reason && { reason: answer.reason }) };
    case "failed":
      return { kind: answer.kind, code: getSystemErrorName(-answer.errno) };
    default:
      return { kind: answer.kind };
  }
}
