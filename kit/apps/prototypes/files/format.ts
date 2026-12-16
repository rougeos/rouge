// How the Files prototype writes sizes, dates and counts, as Finder writes them (in English, in
// UTC so pictures are the same on every machine). No JSX: runs under plain Node for the tests.
import { strings } from "./strings.ts";

/** Bytes as Finder shows them: decimal units, whole kilobytes, one decimal for megabytes, two for gigabytes. */
export function formatSize(bytes: number | null): string {
  if (bytes == null) return "--";
  if (bytes === 0) return strings.zeroBytes;
  if (bytes < 1000) return `${bytes} bytes`;
  if (bytes < 1e6) return `${Math.round(bytes / 1e3)} KB`;
  if (bytes < 1e9) return `${(bytes / 1e6).toFixed(1)} MB`;
  return `${(bytes / 1e9).toFixed(2)} GB`;
}

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

function clock(d: Date): string {
  const h = d.getUTCHours();
  const m = String(d.getUTCMinutes()).padStart(2, "0");
  return `${h % 12 === 0 ? 12 : h % 12}:${m} ${h < 12 ? "AM" : "PM"}`;
}

/** "Today at 4:12 PM", "Yesterday at 9:03 AM", or "Jan 3, 2026 at 11:20 AM". */
export function formatDate(seconds: number, now: Date): string {
  const d = new Date(seconds * 1000);
  const day = (x: Date) => Math.floor(x.getTime() / 86_400_000);
  const diff = day(now) - day(d);
  if (diff === 0) return `${strings.today} at ${clock(d)}`;
  if (diff === 1) return `${strings.yesterday} at ${clock(d)}`;
  return `${MONTHS[d.getUTCMonth()]} ${d.getUTCDate()}, ${d.getUTCFullYear()} at ${clock(d)}`;
}

/** "1 item", "212 items", or with a selection "3 of 212 selected". */
export function formatCount(total: number, selected: number): string {
  if (selected > 0) return `${selected.toLocaleString("en-US")} of ${total.toLocaleString("en-US")} selected`;
  return total === 1 ? "1 item" : `${total.toLocaleString("en-US")} items`;
}

/** The next free "untitled folder" name among `names` (Finder's: "untitled folder", then "untitled folder 2"). */
export function untitledName(names: readonly string[]): string {
  const taken = new Set(names.map((n) => n.toLowerCase()));
  const base = strings.untitledFolder;
  if (!taken.has(base)) return base;
  for (let i = 2; ; i++) if (!taken.has(`${base} ${i}`)) return `${base} ${i}`;
}

/** A LIKE pattern that matches `text` anywhere, with LIKE's own wildcards escaped (ESCAPE '\'). */
export function containsPattern(text: string): string {
  return `%${text.replace(/[\\%_]/g, (c) => `\\${c}`)}%`;
}
