// What the operations of this package share: an open directory, and the name of one entry of it.
import { types } from "node:util";
import type { NativeHold } from "@rouge-kit/react/platform";
import { HeldItem } from "./holdEntries.ts";
import type { OpenFile } from "./openFile.ts";

/** The name of one entry of a directory: text, or its exact bytes (a Linux name need not be text). */
export type EntryName = string | Uint8Array;

/** A directory the app opened: a `FileHandle`, the folder that `createFolder` gave, or a descriptor. */
export type OpenDirectory = OpenFile | number;

/** The descriptor of a directory the app opened; `caller` names the operation in the error. */
export function directoryDescriptor(directory: OpenDirectory, caller: string): number {
  const fd = typeof directory === "number" ? directory : directory?.fd;
  // The native module would read another number as some descriptor (NaN as 0).
  if (!Number.isInteger(fd) || (fd | 0) !== fd) {
    throw new TypeError(`${caller}: expected an open directory (a FileHandle, a folder from createFolder, or a descriptor)`);
  }
  return fd;
}

/** Which item is meant, where another can have come under its name. */
export interface ItemOptions {
  /** The item as `holdEntries` holds it, or its identity, as `identifyEntries` or its record in the
   *  Trash gave it. */
  readonly item?: Uint8Array | HeldItem;
}

/** The item asked for, if any, as the native module takes it: its identity, or the hold of it.
 *  Anything else would be read as none asked for. */
export function meantItem(
  { item }: ItemOptions, caller: string,
): { readonly identity?: Uint8Array; readonly hold?: NativeHold; readonly index?: number } {
  if (item === undefined) {
    return {};
  }
  if (item instanceof HeldItem) {
    return { hold: item.hold, index: item.index };
  }
  if (!types.isUint8Array(item)) {
    throw new TypeError(`${caller}: expected item as a Uint8Array or a HeldItem`);
  }
  return { identity: item };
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
