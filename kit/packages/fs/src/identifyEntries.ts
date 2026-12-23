// The lasting identity of an open directory and of entries of it (README.md). The operation is the
// framework's core's (crates/core/src/fs/identity.rs), run by the native module on Node's thread
// pool.
import type { FileHandle } from "node:fs/promises";
import { getSystemErrorName } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, nameBytes, type EntryName } from "./entry.ts";

/** What proves which item this is, or why nothing does. */
export type Identity =
  /** Opaque bytes, to keep and to compare for equality: equal for the same item, on this computer. */
  | { readonly kind: "identified"; readonly identity: Uint8Array }
  /** Nothing proves it: the file system cannot (`fileSystem`), or another volume is mounted at that
   *  name (`otherMount`). */
  | { readonly kind: "unavailable"; readonly reason: "fileSystem" | "otherMount" }
  /** The system refused for another reason: its code, such as `EACCES`. */
  | { readonly kind: "failed"; readonly code: string };

export type EntryIdentity =
  | Identity
  /** No entry has the name. */
  | { readonly kind: "missing" }
  /** The name is not one entry's name: refused before any call. */
  | { readonly kind: "invalidName" };

export interface DirectoryIdentities {
  /** The directory's own. */
  readonly directory: Identity;
  /** One for each name, in the order they were given. */
  readonly entries: readonly EntryIdentity[];
}

// The answers' kinds, by the numbers the native module gives them (crates/node-host/src/fs.rs).
const KINDS = ["identified", "missing", "invalidName", "fileSystem", "otherMount", "failed"] as const;

const NO_NAME = new Uint8Array(0);

/**
 * The lasting identity of the open `directory` and of the entries `names` of it, to know later
 * whether an item is still the same one. It opens nothing, follows no link and changes nothing.
 *
 * An identity stays through an edit in place, a rename and a restart. A file that replaces another
 * under its name has its own. Where the directory has none, no entry has one.
 *
 * `directory` is a directory the app opened, or its descriptor. It may be closed as soon as this
 * returns its promise. Rejects only for a mistake in the caller's code (an argument of another type)
 * or a native module that is missing or older than this package.
 */
export async function identifyEntries(directory: FileHandle | number, names: readonly EntryName[]): Promise<DirectoryIdentities> {
  // No `await` before the native call: it duplicates the descriptor, which the caller may close
  // as soon as it has the promise.
  const fd = directoryDescriptor(directory, "identifyEntries");
  // Text without bytes of its own is sent as the empty name, which is no entry's either.
  const bytes = names.map(name => nameBytes(name, "identifyEntries") ?? NO_NAME);
  const host = loadHost();
  if (!host.identifyEntries) {
    throw new Error("identifyEntries: the native module is older than @rouge-kit/fs; build it again");
  }
  const { kinds, values, identities } = await host.identifyEntries(fd, Buffer.concat(bytes), Uint32Array.from(bytes, b => b.length));
  let start = 0;
  const read = (i: number): EntryIdentity => {
    const kind = KINDS[kinds[i]!]!;
    const value = values[i]!;
    switch (kind) {
      case "identified":
        // A copy: a view would keep every identity of the call, and carry them all to a worker.
        return { kind, identity: identities.slice(start, start += value) };
      case "fileSystem":
      case "otherMount":
        return { kind: "unavailable", reason: kind };
      case "failed":
        return { kind, code: getSystemErrorName(-value) };
      default:
        return { kind };
    }
  };
  // The directory's answer is first, and is never `missing` nor `invalidName`, which are a name's.
  const own = read(0) as Identity;
  return { directory: own, entries: bytes.map((_, i) => read(i + 1)) };
}
