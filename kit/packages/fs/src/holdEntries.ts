// Items held open, to know later whether a name still leads to the same one (README.md). The
// operation is the framework's core's (crates/core/src/fs/held.rs), run by the native module on
// Node's thread pool.
import { getSystemErrorName } from "node:util";
import { loadHost, type NativeHold } from "@rouge-kit/react/platform";
import { directoryDescriptor, nameBytes, type EntryName, type OpenDirectory } from "./entry.ts";

/** How a held item compares with what has a name now. */
export type Still =
  | { readonly kind: "same" }
  /** Another item has the name, or nothing proves which one does. */
  | { readonly kind: "other" }
  | { readonly kind: "missing" }
  /** The item was let go: nothing is known of it any more. */
  | { readonly kind: "released" }
  /** The system could not say: its code, such as `EIO` for a disk that is gone. */
  | { readonly kind: "failed"; readonly code: string };

/**
 * One item held open, from `holdEntries`. It is what `item` takes in the operations, and it is not the
 * item's identity: it means nothing once it is let go, and cannot be saved or sent to another thread.
 */
export class HeldItem {
  /** For the operations of this package: the hold it is part of, and its place there. */
  readonly hold: NativeHold;
  readonly index: number;

  constructor(hold: NativeHold, index: number) {
    this.hold = hold;
    this.index = index;
  }

  /** Whether the entry `name` of `directory` is this item now; without a name, whether the open
   *  `directory` itself is. */
  async isAt(directory: OpenDirectory, name?: EntryName): Promise<Still> {
    // No `await` before the native call, as everywhere.
    const fd = directoryDescriptor(directory, "isAt");
    const bytes = name === undefined ? undefined : nameBytes(name, "isAt");
    if (name !== undefined && !bytes) {
      return { kind: "missing" };
    }
    const answer = await this.hold.isAt(this.index, fd, bytes);
    return answer.kind === "failed" ? { kind: answer.kind, code: getSystemErrorName(-answer.errno!) } : { kind: answer.kind };
  }
}

/** The hold of a directory or of an entry, or why there is none. */
export type ItemHold =
  | { readonly kind: "held"; readonly item: HeldItem }
  /** This file system does not keep an item's number for a holder (`fileSystem`), or another volume
   *  is mounted at that name (`otherMount`). */
  | { readonly kind: "unavailable"; readonly reason: "fileSystem" | "otherMount" }
  /** The system refused: its code, such as `EACCES`, or `EMFILE` for an item past what the process
   *  may hold. */
  | { readonly kind: "failed"; readonly code: string };

export type EntryHold =
  | ItemHold
  /** No entry has the name. */
  | { readonly kind: "missing" }
  /** The name is not one entry's name: refused before any call. */
  | { readonly kind: "invalidName" };

export interface Hold {
  /** The directory itself. */
  readonly directory: ItemHold;
  /** One for each name, in the order they were given. */
  readonly entries: readonly EntryHold[];
  /** Lets go of all of them. A second call has nothing to do. */
  release(): Promise<void>;
}

export interface HoldOptions {
  /** Lets go of the hold when it is aborted, also later. Aborted before the hold is made, the promise
   *  rejects with its reason, and nothing is held. */
  readonly signal?: AbortSignal;
}

// The answers' kinds, by the numbers the native module gives them (crates/node-host/src/fs.rs).
const KINDS = ["held", "missing", "invalidName", "fileSystem", "otherMount", "failed"] as const;

const NO_NAME = new Uint8Array(0);

/**
 * Holds the open `directory` and the entries `names` of it, to know at the end of an action whether
 * each name still leads to the item it led to here: also on a FAT or an exFAT stick, where
 * `identifyEntries` has no answer. Nothing is read or changed.
 *
 * Hold only what an action is about, and release when it ends: what is held keeps its volume from
 * being ejected. `releaseHeld` lets go of everything on a volume.
 *
 * `directory` may be closed as soon as this returns its promise. Rejects when `signal` is aborted,
 * for a mistake in the caller's code or for a native module that is missing or older than this
 * package.
 */
export async function holdEntries(directory: OpenDirectory, names: readonly EntryName[], { signal }: HoldOptions = {}): Promise<Hold> {
  // No `await` before the native call: it duplicates the descriptor, and takes the place in line that
  // `releaseHeld` waits for.
  const fd = directoryDescriptor(directory, "holdEntries");
  const bytes = names.map(name => nameBytes(name, "holdEntries") ?? NO_NAME);
  const host = loadHost();
  if (!host.holdEntries) {
    throw new Error("holdEntries: the native module is older than @rouge-kit/fs; build it again");
  }
  signal?.throwIfAborted();
  const { kinds, values, hold } = await host.holdEntries(fd, Buffer.concat(bytes), Uint32Array.from(bytes, b => b.length));
  let next = 0;
  const read = (i: number): EntryHold => {
    const kind = KINDS[kinds[i]!]!;
    switch (kind) {
      case "held":
        return { kind, item: new HeldItem(hold, next++) };
      case "fileSystem":
      case "otherMount":
        return { kind: "unavailable", reason: kind };
      case "failed":
        return { kind, code: getSystemErrorName(-values[i]!) };
      default:
        return { kind };
    }
  };
  const answers = {
    // The open directory has no `missing` or `invalidName`.
    directory: read(0) as ItemHold,
    entries: names.map((_, i) => read(i + 1)),
  };
  const release = async () => {
    signal?.removeEventListener("abort", abort);
    await hold.release();
  };
  const abort = () => void release();
  if (signal?.aborted) {
    await release();
    throw signal.reason;
  }
  signal?.addEventListener("abort", abort, { once: true });
  return { ...answers, release };
}
