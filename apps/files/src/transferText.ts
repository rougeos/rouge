import { currentLanguage, languageTag, plural, t } from "@rouge-kit/intl";
import { destinationName, isNameKey } from "./byteNames.ts";
import { isConfirmed, type QueuedTransfer, type TransferResult } from "./transferQueue.ts";
import type { TransferEvidence } from "./useTransfers.ts";

const locale = languageTag(currentLanguage());
const units = ["byte", "kilobyte", "megabyte", "gigabyte", "terabyte"].map(unit =>
  new Intl.NumberFormat(locale, { style: "unit", unit, unitDisplay: "short", maximumFractionDigits: 1 }));

function bytes(value: number) {
  const index = value >= 1e12 ? 4 : value >= 1e9 ? 3 : value >= 1e6 ? 2 : value >= 1e3 ? 1 : 0;
  return units[index].format(value / 1000 ** index);
}

export function formatRate(rate: number) {
  const speed = bytes(rate);
  return rate === 0 ? t`0 B/s` : t`${speed}/s`;
}

export function displayName(name: string) {
  return isNameKey(name) ? destinationName(name) : t.string`Invalid name`;
}

export function location(folder: string) {
  return folder ? folder.split("/").map(displayName).join("/") : t.string`Home`;
}

export function transferTitle(row: QueuedTransfer | TransferEvidence) {
  const request = "request" in row ? row.request : row;
  const name = displayName(request.targetName);
  const destination = location(request.destination);
  const isMove = request.operation === "move";
  if (isConfirmed(row.result)) {
    return isMove ? t`Moved ${name} to ${destination}` : t`Copied ${name} to ${destination}`;
  }
  if (row.result?.kind === "canceled") return name;
  if (row.result || "request" in row) return t`${destination}/${name}`;
  return isMove ? t`Moving ${name} to ${destination}` : t`Copying ${name} to ${destination}`;
}

export function outcome(result: TransferResult) {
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
    case "intoItself": return t`Can’t move into itself`;
    case "invalidName": return t`Invalid name`;
    case "unsupported": return t`Transfer not supported`;
    case "failed": return t`Transfer failed`;
  }
}

export function transferCount(count: number) {
  return t`${plural(count, { one: "# transfer", other: "# transfers" })}`;
}

export function compareSizes(incoming: number, existing: number) {
  const next = bytes(incoming);
  const current = bytes(existing);
  return t`${next} vs. ${current}`;
}

export function transferred(completed: number, total: number | undefined) {
  const written = bytes(completed);
  if (total === undefined) return written;
  const size = bytes(total);
  return t`${written} of ${size}`;
}
