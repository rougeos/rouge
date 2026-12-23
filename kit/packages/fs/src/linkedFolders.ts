// Which links of an open folder lead to a folder inside another one (README.md). The operation is the
// framework's core's (crates/core/src/fs/links.rs), run by the native module on a thread of its own.
import type { FileHandle } from "node:fs/promises";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, nameBytes, type EntryName } from "./entry.ts";

export interface LinkedFoldersOptions {
  /** The open directory that a link may not lead out of, such as the person's home. The directory of
   *  the links is that one or inside it. */
  readonly within: FileHandle | number;
  /** Gives the call up: its promise rejects at once with the signal's reason. */
  readonly signal?: AbortSignal;
}

export type LinkTarget =
  /** A link to a folder inside `within`, or to that one itself, which the app may list. `path` is its
   *  real place: the names from `within` down, as bytes, none of them a link's. `[]` is `within`. */
  | { readonly kind: "folder"; readonly path: readonly Uint8Array[] }
  /** A link to a file or to a folder outside, a broken one, one that goes in a circle, or an entry that
   *  is no link. */
  | { readonly kind: "other" }
  /** No entry has the name. */
  | { readonly kind: "missing" }
  /** It could not be told: no right to look or to list, or a disk that did not answer in two seconds. */
  | { readonly kind: "unknown" }
  /** The name is not one entry's name: refused before any call. */
  | { readonly kind: "invalidName" };

const MOST_NAMES = 256;

const NO_NAME = new Uint8Array(0);

/**
 * Where each of the entries `names` of the open `directory` leads: one answer for each, in their
 * order. At most 256 names a call. Nothing is opened for the app, and nothing changes.
 *
 * An answer is for the look of a row. Before the app goes to the folder, it asks again for that one
 * name and opens the `path` of that answer, name by name from `within`, following no link.
 *
 * Both directories may be closed as soon as this returns its promise. Rejects when `signal` is
 * aborted, for a mistake in the caller's code (an argument of another type, too many names) or for a
 * native module that is missing or older than this package.
 */
export async function linkedFolders(
  directory: FileHandle | number, names: readonly EntryName[], { within, signal }: LinkedFoldersOptions,
): Promise<readonly LinkTarget[]> {
  // No `await` before the native call: it duplicates the descriptors, which the caller may close
  // as soon as it has the promise.
  const fd = directoryDescriptor(directory, "linkedFolders");
  const outer = directoryDescriptor(within, "linkedFolders");
  if (names.length > MOST_NAMES) {
    throw new RangeError(`linkedFolders: at most ${MOST_NAMES} names a call`);
  }
  // Text without bytes of its own is sent as the empty name, which is no entry's either.
  const bytes = names.map(name => nameBytes(name, "linkedFolders") ?? NO_NAME);
  const host = loadHost();
  if (!host.linkedFolders || !host.NativeCancel) {
    throw new Error("linkedFolders: the native module is older than @rouge-kit/fs; build it again");
  }
  signal?.throwIfAborted();
  const cancel = new host.NativeCancel();
  const answers = host.linkedFolders(fd, bytes, outer, cancel);
  // An abort waits for nothing: a disk that does not answer would keep the native call from ending.
  return await new Promise((resolve, reject) => {
    const abort = () => {
      cancel.cancel();
      reject(signal?.reason);
    };
    signal?.addEventListener("abort", abort, { once: true });
    void answers.then(resolve, reject).finally(() => signal?.removeEventListener("abort", abort));
  });
}
