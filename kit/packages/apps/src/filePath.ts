import { types } from "node:util";

/** An absolute path. Text is passed as UTF-8, bytes exactly as they are (a Linux name need not be
 *  text). */
export type FilePath = string | Uint8Array;

/** The path's bytes. Throws for one that no file can have, a mistake in the caller's code. */
export function pathBytes(path: FilePath): Uint8Array {
  if (typeof path !== "string" && !types.isUint8Array(path)) {
    throw new TypeError("expected a file's path as a string or a Uint8Array");
  }
  const bytes = typeof path === "string" ? Buffer.from(path) : path;
  if (typeof path === "string" && bytes.toString() !== path) {
    throw new TypeError("a file's path holds half of a surrogate pair, which has no bytes: pass the name's own bytes");
  }
  if (bytes[0] !== 0x2f) {
    throw new TypeError("expected an absolute path");
  }
  if (bytes.includes(0)) {
    throw new TypeError("a file's path holds a zero byte");
  }
  return bytes;
}

/** The path or the name that bytes are: text where they are text, else the bytes. */
export function toFilePath(bytes: Uint8Array): FilePath {
  const text = Buffer.from(bytes).toString();
  return Buffer.from(text).equals(bytes) ? text : bytes;
}
