// The record of an item in the Trash (README.md). The operation is the framework's core's
// (crates/core/src/fs/trash.rs), run by the native module on Node's thread pool.
import { getSystemErrorName } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, nameBytes, type EntryName, type OpenDirectory } from "./entry.ts";

/** What is known of an item in the Trash. Another program's record can leave any of it out. */
export interface TrashRecord {
  /** Where the item was, as bytes: from the top of the Trash's volume, or absolute if it begins with
   *  `/`. */
  readonly path: Uint8Array | undefined;
  /** When it was deleted, in the person's time and without a zone: `YYYY-MM-DDThh:mm:ss`. */
  readonly deletedAt: string | undefined;
  /** The identity of the folder it was in, as `identifyEntries` gives it. */
  readonly parent: Uint8Array | undefined;
  /** The item's own, for `putBack`. */
  readonly item: Uint8Array | undefined;
  /** True: something in it may be gone: a removal of it began and did not end. False means nothing:
   *  where the record could not be written, nothing on the disk tells a whole folder from a partly
   *  removed one. What is sure comes only from `removeFromTrash`'s answer: `removed` above 0. */
  readonly isPartial: boolean;
}

export type TrashRecordResult =
  | ({ readonly kind: "read" } & TrashRecord)
  /** The item has no record. */
  | { readonly kind: "missing" }
  /** What has the record's name is not one. */
  | { readonly kind: "unreadable" }
  /** The name is not one entry's name: refused before any call. */
  | { readonly kind: "invalidName" }
  /** The folder has no `info` that is the person's own, on its volume. */
  | { readonly kind: "noTrash" }
  /** The system refused for another reason: its code, such as `EACCES`. */
  | { readonly kind: "failed"; readonly code: string };

/**
 * The record of the item `name` of the open Trash folder `trash`: where it was, and when it was
 * deleted.
 *
 * The directory may be closed as soon as this returns its promise. Rejects only for a mistake in the
 * caller's code (an argument of another type) or a native module that is missing or older than this
 * package.
 */
export async function readTrashRecord(trash: OpenDirectory, name: EntryName): Promise<TrashRecordResult> {
  // No `await` before the native call: it duplicates the descriptor, which the caller may close
  // as soon as it has the promise.
  const directory = directoryDescriptor(trash, "readTrashRecord");
  const bytes = nameBytes(name, "readTrashRecord");
  if (!bytes) {
    return { kind: "invalidName" };
  }
  const host = loadHost();
  if (!host.readTrashRecord) {
    throw new Error("readTrashRecord: the native module is older than @rouge-kit/fs; build it again");
  }
  const answer = await host.readTrashRecord(directory, bytes);
  switch (answer.kind) {
    case "read":
      return {
        kind: answer.kind, path: answer.path, deletedAt: answer.deletedAt, parent: answer.parent, item: answer.item, isPartial: answer.isPartial ?? false,
      };
    case "failed":
      return { kind: answer.kind, code: getSystemErrorName(-answer.errno) };
    default:
      return { kind: answer.kind };
  }
}
