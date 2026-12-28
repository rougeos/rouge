// A number of bytes as the person reads it, in the app's language: thousands, as disks are sold, and
// one decimal at the most ("15.4 GB", "812 kB", "0 bytes").
import { currentLanguage, languageTag } from "./language.ts";

const UNITS = ["byte", "kilobyte", "megabyte", "gigabyte", "terabyte"] as const;

const made = new Map<string, Intl.NumberFormat>();

/** `bytes` with its unit. */
export function formatSize(bytes: number): string {
  const step = Math.min(UNITS.length - 1, Math.floor(Math.log10(Math.max(1, bytes)) / 3));
  const unit = UNITS[step];
  const language = languageTag(currentLanguage());
  const key = `${language} ${unit}`;
  let formatter = made.get(key);
  if (!formatter) {
    formatter = new Intl.NumberFormat(language, { style: "unit", unit, unitDisplay: unit === "byte" ? "long" : "short", maximumFractionDigits: 1 });
    made.set(key, formatter);
  }
  return formatter.format(bytes / 1000 ** step);
}
