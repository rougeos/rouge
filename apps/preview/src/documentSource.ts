import { isUtf8 } from "node:buffer";
import { constants } from "node:fs";
import { open } from "node:fs/promises";
import { openRegularFile, type FileFacts, type OpenFile, type OpenResult } from "@rouge-kit/fs";

export class MissingDocument extends Error {}

// A file's numbers are unsigned in Kit's facts and signed in Node's bigint stats. The document
// portal gives a sandbox inode numbers over the whole range, so half of them differ by sign alone.
const isSameNumber = (a: bigint, b: bigint) => BigInt.asUintN(64, a) === BigInt.asUintN(64, b);

export function sameDocument(a: FileFacts, b: FileFacts) {
  return isSameNumber(a.dev, b.dev) && isSameNumber(a.ino, b.ino) && a.size === b.size
    && a.mtimeNs === b.mtimeNs && a.ctimeNs === b.ctimeNs;
}

// Keep one immutable copy of the exact selection for all its pages. The
// slash and dot bytes have the same meaning even in a non-UTF-8 path.
function documentParts(path: string | Uint8Array) {
  const bytes = Buffer.from(path);
  if (bytes[0] !== 47 || bytes.includes(0) || (typeof path === "string" && bytes.toString() !== path)) {
    return;
  }
  let start = 1;
  while (start <= bytes.length) {
    const end = bytes.indexOf("/", start);
    const part = bytes.subarray(start, end < 0 ? bytes.length : end);
    if (!part.length || (part[0] === 46 && (part.length === 1 || (part.length === 2 && part[1] === 46)))) {
      return;
    }
    if (end < 0) {
      return { parent: bytes.subarray(0, Math.max(1, start - 1)), name: part };
    }
    start = end + 1;
  }
}

// One source per launch item, including another open of the same path.
// The first successful handoff fixes the version for later page requests.
export function documentSource(path: string | Uint8Array) {
  const parts = documentParts(path);
  let version: FileFacts | undefined;

  const read = async (signal: AbortSignal): Promise<OpenFile & { readonly facts: FileFacts }> => {
    signal.throwIfAborted();
    if (!parts) {
      throw new Error("Invalid document path");
    }
    const { parent, name } = parts;
    const directory = await open(parent, constants.O_DIRECTORY | constants.O_NOFOLLOW | constants.O_RDONLY);
    let result: OpenResult | undefined;
    try {
      try {
        signal.throwIfAborted();
        result = await openRegularFile(directory, name);
      } finally {
        await directory.close();
      }
      // An open cannot be interrupted. Accept only a live request, with
      // no await between checking the version and handing the file over.
      signal.throwIfAborted();
      if (result.kind === "missing") {
        throw new MissingDocument("Unavailable document");
      }
      if (result.kind !== "opened") {
        throw new Error("Unavailable document");
      }
      const { file, facts } = result;
      if (version && !sameDocument(version, facts)) {
        throw new Error("Changed document");
      }
      version ??= facts;
      return { get fd() { return file.fd; }, close: file.close, facts };
    } catch (error) {
      if (result?.kind === "opened") {
        await result.file.close();
      }
      throw error;
    }
  };
  return Object.assign(read, { displayName: parts && isUtf8(parts.name) ? parts.name.toString() : undefined });
}
