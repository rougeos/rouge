import { constants } from "node:fs";
import { open } from "node:fs/promises";
import { openRegularFile, type FileFacts, type OpenFile, type OpenResult } from "@rouge-kit/fs";

export function sameDocument(a: FileFacts, b: FileFacts) {
  return a.dev === b.dev && a.ino === b.ino && a.size === b.size
    && a.mtimeNs === b.mtimeNs && a.ctimeNs === b.ctimeNs;
}

// One source per launch item, including another open of the same path.
// The first successful handoff fixes the version for later page requests.
export function documentSource(path: string) {
  const split = path.lastIndexOf("/");
  const name = path.slice(split + 1);
  let version: FileFacts | undefined;

  return async (signal: AbortSignal): Promise<OpenFile & { readonly facts: FileFacts }> => {
    signal.throwIfAborted();
    if (!path.startsWith("/") || !name || name === "." || name === ".."
      || path.includes("\0") || Buffer.from(path).toString() !== path) {
      throw new Error("Invalid document path");
    }
    const parent = path.slice(0, split) || "/";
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
}
