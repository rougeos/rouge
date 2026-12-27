import { currentLanguage, languageTag } from "@rouge-kit/intl";
import type { StorageReport } from "./useStorage.ts";

// Use decimal units throughout, including the disk's advertised capacity.
export function storageSize(bytes: number): string {
  const unit = bytes >= 1e9 ? "gigabyte" : bytes >= 1e6 ? "megabyte" : bytes >= 1e3 ? "kilobyte" : "byte";
  const scale = { gigabyte: 1e9, megabyte: 1e6, kilobyte: 1e3, byte: 1 }[unit];
  return new Intl.NumberFormat(languageTag(currentLanguage()), {
    style: "unit", unit, unitDisplay: unit === "byte" ? "long" : "short", maximumFractionDigits: 1,
  }).format(bytes / scale);
}

// Only disjoint measurements from the same disk reading can share a bar.
export function storageAppBytes({ account, programBytes, sharedRuntimes }: StorageReport) {
  return account.appData === undefined || programBytes === undefined || sharedRuntimes === undefined
    ? undefined : account.appData + programBytes + sharedRuntimes;
}

// A per-app estimate is for the detail rows only.
export function storageEstimate(data: number | undefined, program: number | undefined) {
  return data === undefined || program === undefined ? undefined : storageSize(data + program);
}
