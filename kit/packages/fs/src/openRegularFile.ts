// Opening an entry of an open directory only if it is a regular file (README.md). The operation is
// the framework's core's (crates/core/src/fs/open.rs), run by the native module on Node's thread
// pool.
import { getSystemErrorName } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, nameBytes, type EntryName, type OpenDirectory } from "./entry.ts";
import { openFile, type OpenFile } from "./openFile.ts";

/** What the file was when it was opened, to compare later with `fstat(fd, { bigint: true })`. */
export interface FileFacts {
  /** As Node gives it: signed, so negative for a number from 2^63 up. Compare it, never order it. */
  readonly dev: bigint;
  /** Signed, as `dev`. A document portal's files have negative ones half the time. */
  readonly ino: bigint;
  readonly size: bigint;
  readonly mtimeNs: bigint;
  readonly ctimeNs: bigint;
}

/** How an open ended. Only `opened` leaves anything open. */
export type OpenResult =
  | { readonly kind: "opened"; readonly file: OpenFile; readonly facts: FileFacts }
  /** The entry is a link (even to a file), a folder, a pipe, a socket or a device. */
  | { readonly kind: "notRegular" }
  /** No entry has the name, or the file was withdrawn before it was open (a document shared through
   *  a portal). */
  | { readonly kind: "missing" }
  /** The name is not one entry's name: refused before any call. */
  | { readonly kind: "invalidName" }
  /** The system refused for another reason: its code, such as `EACCES`. */
  | { readonly kind: "failed"; readonly code: string };

/**
 * Opens the entry `name` of the open `directory` for reading, only if it is a regular file. What is
 * opened is what had the name at one moment, and a link is never followed.
 *
 * `directory` is a directory the app opened, or its descriptor. It may be closed as soon as this
 * returns its promise. The caller closes the file. Rejects only for a mistake in the caller's code
 * (an argument of another type) or a native module that is missing or older than this package.
 */
export async function openRegularFile(directory: OpenDirectory, name: EntryName): Promise<OpenResult> {
  // No `await` before the native call: it duplicates the descriptor, which the caller may close
  // as soon as it has the promise.
  const fd = directoryDescriptor(directory, "openRegularFile");
  const bytes = nameBytes(name, "openRegularFile");
  if (!bytes) {
    return { kind: "invalidName" };
  }
  const host = loadHost();
  if (!host.openRegularFile) {
    throw new Error("openRegularFile: the native module is older than @rouge-kit/fs; build it again");
  }
  const answer = await host.openRegularFile(fd, bytes);
  if (!("kind" in answer)) {
    return { kind: "opened", file: openFile(answer, "openRegularFile"), facts: answer.facts };
  }
  return answer.kind === "failed" ? { kind: answer.kind, code: getSystemErrorName(-answer.errno) } : { kind: answer.kind };
}
