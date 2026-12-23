// What the operations of this package share: an open directory, and the name of one entry of it.
import type { FileHandle } from "node:fs/promises";
import { types } from "node:util";

/** The name of one entry of a directory: text, or its exact bytes (a Linux name need not be text). */
export type EntryName = string | Uint8Array;

/** The descriptor of a directory the app opened; `caller` names the operation in the error. */
export function directoryDescriptor(directory: FileHandle | number, caller: string): number {
  const fd = typeof directory === "number" ? directory : directory?.fd;
  // The native module would read another number as some descriptor (NaN as 0).
  if (!Number.isInteger(fd) || (fd | 0) !== fd) {
    throw new TypeError(`${caller}: expected an open directory (a FileHandle or its descriptor)`);
  }
  return fd;
}

/** Which item is meant, where another can have come under its name. */
export interface ItemOptions {
  /** Its identity, as `identifyEntries` or its record in the Trash gave it. */
  readonly item?: Uint8Array;
}

/** The identity asked for, if any; anything else would be read as none asked for. */
export function itemBytes({ item }: ItemOptions, caller: string): Uint8Array | undefined {
  if (item !== undefined && !types.isUint8Array(item)) {
    throw new TypeError(`${caller}: expected item as a Uint8Array`);
  }
  return item;
}

/** A name's bytes; undefined for text that has none of its own (half of a surrogate pair, which
 *  the encoding would silently turn into another character). */
export function nameBytes(name: EntryName, caller: string): Uint8Array | undefined {
  if (typeof name === "string") {
    const bytes = Buffer.from(name);
    return bytes.toString() === name ? bytes : undefined;
  }
  if (!types.isUint8Array(name)) {
    throw new TypeError(`${caller}: expected a name as a string or a Uint8Array`);
  }
  return name;
}
