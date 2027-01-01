// Giving a folder's copy what the first folder has beside its content (README.md). The operation is
// the framework's core's (crates/core/src/fs/attributes.rs), run by the native module on Node's thread
// pool.
import { getSystemErrorName } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, type OpenDirectory } from "./entry.ts";
import type { NotKept } from "./notKept.ts";

export type CopyAttributesResult =
  /** Done. `notKept` is what `to` does not have like `from`: empty when all came. */
  | { readonly kind: "copied"; readonly notKept: readonly NotKept[] }
  /** One of the two is not a folder (`ENOTDIR`), or could not be looked at: nothing was changed. */
  | { readonly kind: "failed"; readonly code: string; readonly side: "from" | "to" };

/**
 * Gives the open folder `to` what the open folder `from` has beside its content and its times: its
 * attributes, its permissions and its access lists. An app that copies a folder calls it when the
 * content is there, and sets no mode of its own: with an access list, the group bits of a mode are
 * not what the group has.
 *
 * Both may be closed as soon as this returns its promise. Rejects only for a mistake in the caller's
 * code or a native module that is missing or older than this package.
 */
export async function copyAttributes(from: OpenDirectory, to: OpenDirectory): Promise<CopyAttributesResult> {
  // No `await` before the native call: it duplicates the descriptors.
  const fromFd = directoryDescriptor(from, "copyAttributes");
  const toFd = directoryDescriptor(to, "copyAttributes");
  const host = loadHost();
  if (!host.copyAttributes) {
    throw new Error("copyAttributes: the native module is older than @rouge-kit/fs; build it again");
  }
  const answer = await host.copyAttributes(fromFd, toFd);
  return answer.kind === "copied"
    ? { kind: answer.kind, notKept: answer.notKept }
    : { kind: answer.kind, code: getSystemErrorName(-answer.errno), side: answer.side };
}
