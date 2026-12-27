// Letting go of everything held on one volume (README.md; crates/core/src/fs/held.rs).
import { getSystemErrorName } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, type OpenDirectory } from "./entry.ts";

/**
 * Lets go of every item that this process holds on the volume of the open `directory`, also of those
 * that a `holdEntries` already called is still about to hold. For when an eject begins: after it,
 * holds keep the volume busy no longer, and each held item answers `released`.
 *
 * What the app has open itself (directories, files, watchers, copies that run) is its own to close,
 * `directory` too. Rejects with the system's `code` if the volume cannot be told.
 */
export async function releaseHeld(directory: OpenDirectory): Promise<void> {
  const fd = directoryDescriptor(directory, "releaseHeld");
  const host = loadHost();
  if (!host.releaseHeld) {
    throw new Error("releaseHeld: the native module is older than @rouge-kit/fs; build it again");
  }
  const errno = await host.releaseHeld(fd);
  if (errno !== null && errno !== undefined) {
    throw Object.assign(new Error("releaseHeld: the volume could not be told"), { code: getSystemErrorName(-errno) });
  }
}
