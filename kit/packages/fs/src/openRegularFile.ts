// Opening an entry of an open directory only if it is a regular file (README.md). The operation is
// the framework's core's (crates/core/src/fs/open.rs), run by the native module on Node's thread
// pool.
import type { FileHandle } from "node:fs/promises";
import { getSystemErrorName } from "node:util";
import { loadHost, type NativeOpenedFile } from "@rouge-kit/react/platform";
import { directoryDescriptor, nameBytes, type EntryName } from "./entry.ts";

/** A file open for reading, which whoever opened it closes. A `FileHandle` is one too. */
export interface OpenFile {
  /** Its descriptor, valid until `close`; -1 after it. Keep the object for as long as the number is
   *  used: a file whose object is dropped is closed. */
  readonly fd: number;
  /** Closes it. A second call does nothing. */
  readonly close: () => Promise<void>;
}

/** What the file was when it was opened, to compare later with `fstat(fd, { bigint: true })`. */
export interface FileFacts {
  readonly dev: bigint;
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

// A forgotten `close` is said in development, as Node says it of its own handles. The native module
// closes the file by itself.
const forgotten = process.env.NODE_ENV === "production" ? undefined : new FinalizationRegistry<undefined>(() => {
  process.emitWarning("openRegularFile: an open file was dropped without close(); close each file it opens");
});

/**
 * Opens the entry `name` of the open `directory` for reading, only if it is a regular file. What is
 * opened is what had the name at one moment, and a link is never followed.
 *
 * `directory` is a directory the app opened, or its descriptor. It may be closed as soon as this
 * returns its promise. The caller closes the file. Rejects only for a mistake in the caller's code
 * (an argument of another type) or a native module that is missing or older than this package.
 */
export async function openRegularFile(directory: FileHandle | number, name: EntryName): Promise<OpenResult> {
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
    return { kind: "opened", file: openFile(answer), facts: answer.facts };
  }
  return answer.kind === "failed" ? { kind: answer.kind, code: getSystemErrorName(-answer.errno) } : { kind: answer.kind };
}

function openFile(native: NativeOpenedFile): OpenFile {
  forgotten?.register(native, undefined, native);
  return {
    get fd() {
      return native.fd;
    },
    close: () => {
      forgotten?.unregister(native);
      return native.close();
    },
  };
}
