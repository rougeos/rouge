// Moving an item to the Trash without ever replacing one there (README.md). The operation is the
// framework's core's (crates/core/src/fs/trash.rs), run by the native module on Node's thread pool.
import { getSystemErrorName, types } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, meantItem, nameBytes, type EntryName, type ItemOptions, type OpenDirectory } from "./entry.ts";
import type { Entry } from "./moveWithoutReplacing.ts";

/** What the Trash records of an item. */
export interface TrashedFrom {
  /** Where the item was, from the top of the Trash's volume: `Trips/Map.jpg`. Not absolute, and
   *  without a `..`. */
  readonly path: EntryName;
  readonly deletedAt: Date;
}

/** How a move to the Trash ended. Only `trashed` changed anything. */
export type TrashResult =
  /** `name` is the item's name in the Trash, which is another one where its own was taken. */
  | { readonly kind: "trashed"; readonly name: Uint8Array }
  /** The directory has no entry of that name. */
  | { readonly kind: "missing" }
  /** The entry of that name is not `item`, or nothing proves that it is. */
  | { readonly kind: "otherItem" }
  /** The item and the Trash are not on one volume, or not reached through one mount. */
  | { readonly kind: "otherVolume" }
  /** The item is a folder with the Trash inside it. */
  | { readonly kind: "intoItself" }
  /** This file system cannot promise a move that does not replace. */
  | { readonly kind: "unsupported" }
  /** The item's name is not one entry's name: refused before any call. */
  | { readonly kind: "invalidName" }
  /** The folder has no `files` and `info` that are the person's own, on its volume. */
  | { readonly kind: "noTrash" }
  /** The system refused for another reason: its code, such as `EACCES` or `ENOSPC`. */
  | { readonly kind: "failed"; readonly code: string };

/**
 * Moves the entry `from` to the open Trash folder `trash`, under its own name there or the next free
 * one, with a record of where it was. The record is written first: a computer that stops in between
 * leaves a record without an item, never an item without a record. Given `item`, another item that
 * has come under the name is not moved, unless it came in the very short time between the comparison
 * and the move: `trashed` does not prove which one it was (README.md, "What the two moves promise").
 *
 * Both directories may be closed as soon as this returns its promise. Rejects only for a mistake in
 * the caller's code (an argument of another type, a path or a date that cannot be recorded) or a
 * native module that is missing or older than this package.
 */
export async function moveToTrash(
  from: Entry,
  trash: OpenDirectory,
  record: TrashedFrom,
  options: ItemOptions = {},
): Promise<TrashResult> {
  // No `await` before the native call: it duplicates the descriptors, which the caller may close
  // as soon as it has the promise.
  const directory = directoryDescriptor(from.directory, "moveToTrash");
  const trashDirectory = directoryDescriptor(trash, "moveToTrash");
  const path = placeBytes(record.path);
  const deletedAt = localTime(record.deletedAt);
  const item = meantItem(options, "moveToTrash");
  const name = nameBytes(from.name, "moveToTrash");
  if (!name) {
    return { kind: "invalidName" };
  }
  const host = loadHost();
  if (!host.moveToTrash) {
    throw new Error("moveToTrash: the native module is older than @rouge-kit/fs; build it again");
  }
  const answer = await host.moveToTrash(directory, name, item.identity, trashDirectory, path, deletedAt, item.hold, item.index);
  switch (answer.kind) {
    case "trashed":
      return { kind: answer.kind, name: answer.trashName };
    case "failed":
      return { kind: answer.kind, code: getSystemErrorName(-answer.errno) };
    default:
      return { kind: answer.kind };
  }
}

/** The bytes of a path that goes down only, as the record can hold it. */
function placeBytes(path: EntryName): Uint8Array {
  const bytes = nameBytes(path, "moveToTrash");
  const text = bytes && Buffer.from(bytes).toString("latin1");
  if (!text || text.startsWith("/") || text.includes("\0") || text.split("/").includes("..")) {
    throw new RangeError("moveToTrash: expected the item's path from the top of the Trash's volume");
  }
  return bytes!;
}

/** The person's time as the record has it: `YYYY-MM-DDThh:mm:ss`, without a zone. */
function localTime(date: Date): string {
  if (!types.isDate(date)) {
    throw new TypeError("moveToTrash: expected deletedAt as a Date");
  }
  const year = date.getFullYear();
  if (!(year >= 0 && year <= 9999)) {
    throw new RangeError("moveToTrash: expected deletedAt in a year of four digits");
  }
  const two = (n: number) => String(n).padStart(2, "0");
  const day = `${String(year).padStart(4, "0")}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
  return `${day}T${two(date.getHours())}:${two(date.getMinutes())}:${two(date.getSeconds())}`;
}
