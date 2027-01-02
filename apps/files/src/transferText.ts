import { formatSize, plural, t } from "@rouge-kit/intl";
import { destinationName, isNameKey } from "./byteNames.ts";
import { isConfirmed, type QueuedTransfer, type TransferResult } from "./transferQueue.ts";
import type { TransferEvidence } from "./useTransfers.ts";

export function formatRate(rate: number) {
  const speed = formatSize(rate);
  return rate === 0 ? t`0 B/s` : t`${speed}/s`;
}

export function displayName(name: string) {
  return isNameKey(name) ? destinationName(name) : t.string`Invalid name`;
}

export function location(folder: string) {
  if (folder.startsWith("/")) {
    // Copied out of Apps or Config.
    const [top, ...rest] = folder.slice(1).split("/");
    return [top === "apps" ? t.string`Apps` : t.string`Config`, ...rest.map(displayName)].join("/");
  }
  return folder ? folder.split("/").map(displayName).join("/") : t.string`Files`;
}

export function activeTransferTitle(operation: QueuedTransfer["operation"], name: string, destination: string) {
  return operation === "move" ? t`Moving ${name} to ${destination}` : t`Copying ${name} to ${destination}`;
}

export function transferTitle(row: QueuedTransfer | TransferEvidence) {
  const request = "request" in row ? row.request : row;
  const name = displayName(request.targetName);
  const destination = location(request.destination);
  const isMove = request.operation === "move";
  if (isConfirmed(row.result)) {
    return isMove ? t`Moved ${name} to ${destination}` : t`Copied ${name} to ${destination}`;
  }
  if (row.result?.kind === "canceled" && !("request" in row)) return name;
  if (row.result || "request" in row) return t`${destination}/${name}`;
  return activeTransferTitle(request.operation, name, destination);
}

/** Whether a folder copy made its folder and did not put everything in it. */
export function isPartial(result: TransferResult | undefined) {
  return !!result?.folder && result.kind !== "copied";
}

// D549's form of words: why it ended, and how much of the folder is there.
function partialOutcome(result: TransferResult) {
  const { copied, total } = result.folder!;
  if (result.kind === "canceled") {
    return total === undefined ? t`Stopped · ${copied} copied` : t`Stopped · ${copied} of ${total} copied`;
  }
  if (result.kind === "noSpace") {
    return total === undefined ? t`Not enough space · ${copied} copied` : t`Not enough space · ${copied} of ${total} copied`;
  }
  // "2 of 2" under "Incomplete" would say two things.
  if (total !== undefined && copied >= total) {
    return t`Incomplete`;
  }
  return total === undefined ? t`Incomplete · ${copied} copied` : t`Incomplete · ${copied} of ${total} copied`;
}

/** For the sidebar, where a folder's counts do not fit: why it is not whole. */
export function briefOutcome(result: TransferResult, operation: QueuedTransfer["operation"]) {
  if (!isPartial(result)) { return outcome(result, operation); }
  return result.kind === "canceled" ? t`Stopped` : result.kind === "noSpace" ? t`Not enough space` : t`Incomplete`;
}

/** For a copy that is whole but for its permissions and the like. */
export function notKeptText(result: TransferResult | undefined) {
  return result?.kind === "copied" && result.notKept?.length ? t`Not all permissions and details were kept` : undefined;
}

/** The rows that say what could not be kept: the last such row of each paste. */
export function notKeptRows(rows: readonly QueuedTransfer[]): ReadonlySet<QueuedTransfer> {
  const last = new Map<number | string, QueuedTransfer>();
  for (const row of rows) {
    if (notKeptText(row.result)) last.set(row.paste ?? row.id, row);
  }
  return new Set(last.values());
}

/** The first thing a folder copy could not put there. */
export function missingText(result: TransferResult | undefined) {
  const first = result?.folder?.missing[0];
  if (!first) { return undefined; }
  const path = first.path.split("/").map(displayName).join("/");
  return t`Not copied: ${path}`;
}

/** How many more than that one, said apart so that a long path does not push it out of sight. */
export function moreMissingText(result: TransferResult | undefined) {
  const more = result?.folder?.missing.length ? result.folder.failures - 1 : 0;
  return more > 0 ? t`${plural(more, { one: "+# more", other: "+# more" })}` : undefined;
}

export function outcome(result: TransferResult, operation: QueuedTransfer["operation"]) {
  if (isPartial(result)) { return partialOutcome(result); }
  switch (result.kind) {
    case "copied": return result.isFolderUnverified ? t`Copied. Check the destination folder.` : t`Finished`;
    case "moved": return result.destinationStatus === "changed" ? t`Moved. The destination changed.`
      : result.destinationStatus === "unverified" ? t`Moved. Check the destination.` : t`Finished`;
    case "exists": return t`Name in use`;
    case "canceled": return result.isSkipped ? t`Skipped` : t`Stopped`;
    case "noSpace": return t`Not enough space`;
    case "missing": return t`File not found`;
    case "notRegular": return t`Not a regular file`;
    case "otherItem": return t`The selected file was replaced.`;
    case "sourceChanged": return t`The source file changed.`;
    case "otherVolume": return t`Can’t move between disks`;
    case "intoItself": return operation === "move" ? t`Can’t move into itself` : t`Can’t copy into itself`;
    case "invalidName": return t`Invalid name`;
    case "unsupported": return t`Transfer not supported`;
    case "failed": return t`Transfer failed`;
  }
}

export function transferCount(count: number) {
  return t`${plural(count, { one: "# transfer", other: "# transfers" })}`;
}

/** How far a copy that goes by items is. The total is not known where a folder could not be read. */
export function copiedItems(copied: number, total: number | undefined) {
  if (total === undefined) {
    const count = copied;
    return t`${plural(count, { one: "# item", other: "# items" })}`;
  }
  return t`${copied} of ${plural(total, { one: "# item", other: "# items" })}`;
}

export function transferred(completed: number, total: number | undefined) {
  const written = formatSize(completed);
  if (total === undefined) return written;
  const size = formatSize(total);
  return t`${written} of ${size}`;
}
