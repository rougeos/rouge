// Opening a folder below an open one, without leaving it (README.md). The operation is the
// framework's core's (crates/core/src/fs/below.rs), run by the native module on Node's thread pool.
import { getSystemErrorName } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, nameBytes, type EntryName, type OpenDirectory } from "./entry.ts";
import { openedFolder, type Folder } from "./folder.ts";

export interface OpenFolderOptions {
  readonly signal?: AbortSignal;
}

/** How it ended. Only `opened` leaves anything open. */
export type OpenFolderResult =
  /** `folder` is open, for the caller to close. */
  | { readonly kind: "opened"; readonly folder: Folder }
  /** Nothing is at the path. */
  | { readonly kind: "missing" }
  /** The path, or a name on the way, is not a folder's. */
  | { readonly kind: "notFolder" }
  /** The path leads out of the directory given, by `..` or a link, or onto another mount. */
  | { readonly kind: "outside" }
  /** The path is empty or absolute, or is no path: refused before any call. */
  | { readonly kind: "invalidName" }
  /** The system refused for another reason: its code, such as `EACCES`, or `ENOSYS` where it has no
   *  way to promise that the folder is inside. */
  | { readonly kind: "failed"; readonly code: string };

/**
 * Opens the folder at `path` below the open `directory`: never one outside it or on another mount,
 * whatever is renamed or replaced meanwhile. `path` is relative, with `/` between names; `.` is the
 * directory itself.
 *
 * `directory` may be closed as soon as this returns its promise. Rejects with the signal's reason,
 * leaving nothing open, and for a mistake in the caller's code (an argument of another type) or a
 * native module that is missing or older than this package.
 */
export async function openFolder(
  directory: OpenDirectory, path: EntryName, { signal }: OpenFolderOptions = {},
): Promise<OpenFolderResult> {
  // No `await` before the native call: it duplicates the descriptor, which the caller may close
  // as soon as it has the promise.
  const fd = directoryDescriptor(directory, "openFolder");
  const bytes = nameBytes(path, "openFolder");
  signal?.throwIfAborted();
  if (!bytes) {
    return { kind: "invalidName" };
  }
  const host = loadHost();
  if (!host.openFolder) {
    throw new Error("openFolder: the native module is older than @rouge-kit/fs; build it again");
  }
  const answer = await host.openFolder(fd, bytes);
  if ("kind" in answer) {
    signal?.throwIfAborted();
    return answer.kind === "failed" ? { kind: answer.kind, code: getSystemErrorName(-answer.errno) } : { kind: answer.kind };
  }
  const folder = openedFolder(answer, "openFolder");
  if (signal?.aborted) {
    await folder.close();
    throw signal.reason;
  }
  return { kind: "opened", folder };
}
