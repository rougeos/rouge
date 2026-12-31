// Making a folder in an open directory and having it open (README.md). The operation is the framework's
// core's (crates/core/src/fs/folder.rs), run by the native module on Node's thread pool.
import { getSystemErrorName } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, nameBytes, type EntryName, type OpenDirectory } from "./entry.ts";
import { openedFolder, type Folder } from "./folder.ts";

export interface CreateFolderOptions {
  /** Its permissions, less what the process's mask takes away: 0o777, as for `mkdir`, or 0o700 for the
   *  person alone. The person's own are always all there. */
  readonly mode?: number;
}

/** How it ended. Nothing was made after any answer but `created` and `unproven`. */
export type CreateFolderResult =
  /** `folder` is open, for the caller to close. */
  | { readonly kind: "created"; readonly folder: Folder }
  /** An item has the name: a file, a folder (an empty one too) or a link. */
  | { readonly kind: "exists" }
  /** The folder was made and may still be there, but it is not shown to be the one that has the name:
   *  another item has it by now, or none. Nothing is open. */
  | { readonly kind: "unproven"; readonly reason: "otherItem" }
  /** The same, since the system refused to open the folder: its code, such as `EMFILE`. */
  | { readonly kind: "unproven"; readonly reason: "failed"; readonly code: string }
  /** Nothing can be held in this directory (`holdEntries`), or the system is not Linux. */
  | { readonly kind: "unsupported" }
  /** The volume is full, or the person's share of it. */
  | { readonly kind: "noSpace" }
  /** The name is not one entry's name: refused before any call. With `reason`, it is one that the
   *  disk does not take. */
  | { readonly kind: "invalidName"; readonly reason?: "fileSystem" }
  /** The system refused to make it for another reason: its code, such as `EACCES`. */
  | { readonly kind: "failed"; readonly code: string };

/**
 * Makes the folder `name` in the open `directory`, only if no entry has the name, and gives it open:
 * the folder that was made, not whatever has come under its name since.
 *
 * `directory` is a directory the app opened, or its descriptor. It may be closed as soon as this
 * returns its promise. Rejects only for a mistake in the caller's code (an argument of another type)
 * or a native module that is missing or older than this package.
 */
export async function createFolder(
  directory: OpenDirectory, name: EntryName, { mode = 0o777 }: CreateFolderOptions = {},
): Promise<CreateFolderResult> {
  // No `await` before the native call: it duplicates the descriptor, which the caller may close
  // as soon as it has the promise.
  const fd = directoryDescriptor(directory, "createFolder");
  const bytes = nameBytes(name, "createFolder");
  if (!Number.isInteger(mode) || mode < 0o700 || mode > 0o777) {
    throw new TypeError("createFolder: expected mode from 0o700 to 0o777");
  }
  if (!bytes) {
    return { kind: "invalidName" };
  }
  const host = loadHost();
  if (!host.createFolder) {
    throw new Error("createFolder: the native module is older than @rouge-kit/fs; build it again");
  }
  const answer = await host.createFolder(fd, bytes, mode);
  if (!("kind" in answer)) {
    return { kind: "created", folder: openedFolder(answer, "createFolder") };
  }
  switch (answer.kind) {
    case "failed":
      return { kind: "failed", code: getSystemErrorName(-answer.errno) };
    case "unproven":
      return answer.errno === undefined
        ? { kind: "unproven", reason: "otherItem" }
        : { kind: "unproven", reason: "failed", code: getSystemErrorName(-answer.errno) };
    case "invalidName":
      return { kind: answer.kind, ...(answer.reason && { reason: answer.reason }) };
    default:
      return { kind: answer.kind };
  }
}
