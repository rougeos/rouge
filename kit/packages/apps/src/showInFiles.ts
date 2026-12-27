import { loadHost } from "@rouge-kit/react/platform";
import { textBytes } from "./filePath.ts";
import type { ProvenIdentity, ShowResult, ShownItem } from "./showRequests.ts";

// The bounds of kit_core::show_requests.
const MAX_FOLDER_BYTES = 4095;
const MAX_NAME_BYTES = 255;
const MAX_IDENTITY_BYTES = 256;

/**
 * Asks Files to show one measured item, selected, and says whether it did. Call it in the handler of
 * the person's press: Files' window comes forward for that press, and only once Files has found the
 * folder and the item to be the measured ones.
 *
 * One request at a time: another meanwhile is refused (`busy`). It answers within 20 seconds. Rejects
 * only for a mistake in the caller's code. For apps outside a sandbox.
 */
export async function showInFiles(item: ShownItem): Promise<ShowResult> {
  const folder = textBytes(item.folder);
  const name = textBytes(item.name);
  const parts = folder.length === 0 ? [] : Buffer.from(folder).toString("latin1").split("/");
  if (folder.length > MAX_FOLDER_BYTES || !parts.every(part => isName(Buffer.from(part, "latin1")))) {
    throw new TypeError("showInFiles: the folder is not a path from Home");
  }
  if (!isName(name)) {
    throw new TypeError("showInFiles: the name is not one entry's name");
  }
  const folderIdentity = identity(item.was.folder);
  const itemIdentity = identity(item.was.item);
  // The press is taken as this is sent, before anything is waited for.
  const host = loadHost();
  const request = host.OpenRequest && new host.OpenRequest(1);
  const asked = request && host.showInFiles?.(folder, name, folderIdentity, itemIdentity, request);
  if (!asked) {
    throw new Error("showInFiles: the native module is older than @rouge-kit/apps; build it again");
  }
  const { kind, reason } = await asked;
  // The native module says only what the type has.
  return (reason ? { kind, reason } : { kind }) as ShowResult;
}

function isName(name: Uint8Array): boolean {
  const text = Buffer.from(name).toString("latin1");
  return name.length > 0 && name.length <= MAX_NAME_BYTES && text !== "." && text !== ".." && !/[/\0]/.test(text);
}

function identity(of: ProvenIdentity): Uint8Array {
  if (of?.kind !== "identified" || of.identity.length === 0 || of.identity.length > MAX_IDENTITY_BYTES) {
    throw new TypeError("showInFiles: both identities of identifyEntries are needed");
  }
  return of.identity;
}

