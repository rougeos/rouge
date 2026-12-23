// Renaming an entry of an open directory only if its new name is free (D505; README.md). The
// operation is the framework's core's (crates/core/src/fs.rs), run by the native module on Node's
// thread pool.
import type { FileHandle } from "node:fs/promises";
import { getSystemErrorName, types } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";

/** The name of one entry of a directory: text, or its exact bytes (a Linux name need not be text). */
export type EntryName = string | Uint8Array;

/** How a rename ended. Only `renamed` changed anything. */
export type RenameResult =
  | { readonly kind: "renamed" }
  /** An item has the new name already: it and the entry are both as they were. */
  | { readonly kind: "exists" }
  /** No entry has the present name. */
  | { readonly kind: "missing" }
  /** This file system cannot promise a rename that does not replace, as an SMB share cannot. */
  | { readonly kind: "unsupported" }
  /** The present (`from`) or the new (`to`) name is not one entry's name: refused before any call. */
  | { readonly kind: "invalidName"; readonly name: "from" | "to" }
  /** The system refused for another reason: its code, such as `EACCES`, `EROFS` or `ENAMETOOLONG`. */
  | { readonly kind: "failed"; readonly code: string };

/**
 * Renames the entry `from` of the open `directory` to `to`, only if no entry is named `to`. The
 * check and the rename are one call of the system's: an item another program creates under `to`
 * meanwhile is never replaced.
 *
 * `directory` is a directory the app opened, or its descriptor. It may be closed as soon as this
 * returns its promise. Rejects only for a mistake in the caller's code (an argument of another
 * type) or a native module that is missing or older than this package.
 */
export async function renameWithoutReplacing(directory: FileHandle | number, from: EntryName, to: EntryName): Promise<RenameResult> {
  // No `await` before the native call: it duplicates the descriptor, which the caller may close
  // as soon as it has the promise.
  const fd = typeof directory === "number" ? directory : directory?.fd;
  // The native module would read another number as some descriptor (NaN as 0).
  if (!Number.isInteger(fd) || (fd | 0) !== fd) {
    throw new TypeError("renameWithoutReplacing: expected an open directory (a FileHandle or its descriptor)");
  }
  const fromBytes = nameBytes(from);
  if (!fromBytes) {
    return { kind: "invalidName", name: "from" };
  }
  const toBytes = nameBytes(to);
  if (!toBytes) {
    return { kind: "invalidName", name: "to" };
  }
  const host = loadHost();
  if (!host.renameWithoutReplacing) {
    throw new Error("renameWithoutReplacing: the native module is older than @rouge-kit/fs; build it again");
  }
  const answer = await host.renameWithoutReplacing(fd, fromBytes, toBytes);
  switch (answer.kind) {
    case "invalidName":
      return { kind: answer.kind, name: answer.name };
    case "failed":
      return { kind: answer.kind, code: getSystemErrorName(-answer.errno) };
    default:
      return { kind: answer.kind };
  }
}

/** A name's bytes; undefined for text that has none of its own (half of a surrogate pair, which
 *  the encoding would silently turn into another character). */
function nameBytes(name: EntryName): Uint8Array | undefined {
  if (typeof name === "string") {
    const bytes = Buffer.from(name);
    return bytes.toString() === name ? bytes : undefined;
  }
  if (!types.isUint8Array(name)) {
    throw new TypeError("renameWithoutReplacing: expected a name as a string or a Uint8Array");
  }
  return name;
}
