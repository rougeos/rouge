// Moving an entry of one open directory to another only if its name is free there (README.md). The
// operation is the framework's core's (crates/core/src/fs/moving.rs), run by the native module on
// Node's thread pool.
import { getSystemErrorName } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, meantItem, nameBytes, type EntryName, type ItemOptions, type OpenDirectory } from "./entry.ts";

/** One entry of an open directory. */
export interface Entry {
  /** A directory the app opened, or its descriptor. */
  readonly directory: OpenDirectory;
  readonly name: EntryName;
}

/** How a move ended. Only `moved` changed anything. */
export type MoveResult =
  | { readonly kind: "moved" }
  /** The destination has an item of that name: it and the entry are both as they were. */
  | { readonly kind: "exists" }
  /** The source has no entry of that name. */
  | { readonly kind: "missing" }
  /** The entry of that name is not `item`, or nothing proves that it is. */
  | { readonly kind: "otherItem" }
  /** The two directories are not on one volume, or not reached through one mount: two folders of
   *  one disk can answer this too. */
  | { readonly kind: "otherVolume" }
  /** The entry is a folder, and the destination is that folder or inside it. */
  | { readonly kind: "intoItself" }
  /** This file system cannot promise a move that does not replace, as an SMB share cannot. */
  | { readonly kind: "unsupported" }
  /** The name in the source (`from`) or in the destination (`to`) is not one entry's name: refused
   *  before any call. With `reason`, the name is one that the disk does not take. */
  | { readonly kind: "invalidName"; readonly name: "from" | "to"; readonly reason?: "fileSystem" }
  /** The system refused for another reason: its code, such as `EACCES` or `EROFS`; `ENOENT` where
   *  the destination directory was itself removed. */
  | { readonly kind: "failed"; readonly code: string };

/**
 * Moves the entry `from` to `to`, only if the destination has no entry of that name. The check and
 * the move are one call of the system's: an item another program creates there meanwhile is never
 * replaced. Never copies and deletes. Given `item`, another item that has come under the name `from`
 * is not moved; the two are compared just before the move, not in the same call of the system's.
 *
 * Both directories may be closed as soon as this returns its promise. Rejects only for a mistake in
 * the caller's code (an argument of another type) or a native module that is missing or older than
 * this package.
 */
export async function moveWithoutReplacing(from: Entry, to: Entry, options: ItemOptions = {}): Promise<MoveResult> {
  // No `await` before the native call: it duplicates the descriptors, which the caller may close
  // as soon as it has the promise.
  const fromDirectory = directoryDescriptor(from.directory, "moveWithoutReplacing");
  const toDirectory = directoryDescriptor(to.directory, "moveWithoutReplacing");
  const item = meantItem(options, "moveWithoutReplacing");
  const fromName = nameBytes(from.name, "moveWithoutReplacing");
  if (!fromName) {
    return { kind: "invalidName", name: "from" };
  }
  const toName = nameBytes(to.name, "moveWithoutReplacing");
  if (!toName) {
    return { kind: "invalidName", name: "to" };
  }
  const host = loadHost();
  if (!host.moveWithoutReplacing) {
    throw new Error("moveWithoutReplacing: the native module is older than @rouge-kit/fs; build it again");
  }
  const answer = await host.moveWithoutReplacing(fromDirectory, fromName, item.identity, toDirectory, toName, item.hold, item.index);
  switch (answer.kind) {
    case "invalidName":
      return { kind: answer.kind, name: answer.name, ...(answer.reason && { reason: answer.reason }) };
    case "failed":
      return { kind: answer.kind, code: getSystemErrorName(-answer.errno) };
    default:
      return { kind: answer.kind };
  }
}
