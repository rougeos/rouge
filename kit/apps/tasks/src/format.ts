// How the Tasks app writes times, in the manner of the Messages prototype's list (English). Times
// are shown in a zone given as minutes east of UTC: the machine's own in the app, UTC on the
// canvas and in tests so pictures are the same everywhere. No JSX: runs under plain Node.
import { strings } from "./strings.ts";

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const DAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const DAY_S = 86400;

/** The zone of this machine at `at`, in minutes east of UTC. */
export function localOffset(at = new Date()): number {
  return -at.getTimezoneOffset();
}

/** A Date whose UTC fields read as the wall clock in the zone. */
function wall(seconds: number, offset: number): Date {
  return new Date((seconds + offset * 60) * 1000);
}

function clock(d: Date): string {
  const h = d.getUTCHours();
  const m = String(d.getUTCMinutes()).padStart(2, "0");
  return `${h % 12 === 0 ? 12 : h % 12}:${m} ${h < 12 ? "AM" : "PM"}`;
}

/** How long ago, for a list row: Just Now, 3 min ago within the hour, the clock today, Yesterday,
 *  the weekday within a week, else the date as M/D/YY. */
export function ago(seconds: number, now: Date, offset = 0): string {
  const nowS = Math.floor(now.getTime() / 1000);
  const diff = nowS - seconds;
  if (diff < 60) return strings.justNow;
  if (diff < 3600) return strings.minutesAgo(Math.floor(diff / 60));
  const d = wall(seconds, offset);
  const days = Math.floor((nowS + offset * 60) / DAY_S) - Math.floor((seconds + offset * 60) / DAY_S);
  if (days <= 0) return clock(d);
  if (days === 1) return strings.yesterday;
  if (days < 7) return DAYS[d.getUTCDay()]!;
  return `${d.getUTCMonth() + 1}/${d.getUTCDate()}/${String(d.getUTCFullYear()).slice(2)}`;
}

/** A full time, for the details: Today at 4:12 PM, Yesterday at 9:03 AM, or Dec 3, 2026 at 11:20 AM. */
export function fullTime(seconds: number, now: Date, offset = 0): string {
  const d = wall(seconds, offset);
  const days = Math.floor((now.getTime() / 1000 + offset * 60) / DAY_S) - Math.floor((seconds + offset * 60) / DAY_S);
  if (days === 0) return `${strings.today} at ${clock(d)}`;
  if (days === 1) return `${strings.yesterday} at ${clock(d)}`;
  return `${MONTHS[d.getUTCMonth()]} ${d.getUTCDate()}, ${d.getUTCFullYear()} at ${clock(d)}`;
}

/** A time in a task's log, as a list row writes it but always with the clock: Today 3:41 PM,
 *  Yesterday 9:03 AM, Dec 11 4:30 PM, or Dec 11, 2025 4:30 PM in another year. */
export function logTime(seconds: number, now: Date, offset = 0): string {
  const d = wall(seconds, offset);
  const n = wall(Math.floor(now.getTime() / 1000), offset);
  const days = Math.floor((now.getTime() / 1000 + offset * 60) / DAY_S) - Math.floor((seconds + offset * 60) / DAY_S);
  if (days === 0) return `${strings.today} ${clock(d)}`;
  if (days === 1) return `${strings.yesterday} ${clock(d)}`;
  const year = d.getUTCFullYear() === n.getUTCFullYear() ? "" : `, ${d.getUTCFullYear()}`;
  return `${MONTHS[d.getUTCMonth()]} ${d.getUTCDate()}${year} ${clock(d)}`;
}

/** A date with no time (the `created` field): Dec 3, 2026. */
export function fullDate(seconds: number): string {
  const d = new Date(seconds * 1000);
  return `${MONTHS[d.getUTCMonth()]} ${d.getUTCDate()}, ${d.getUTCFullYear()}`;
}

/** A LIKE pattern that matches `text` anywhere, with LIKE's own wildcards escaped (ESCAPE '\'). */
export function containsPattern(text: string): string {
  return `%${text.replace(/[\\%_]/g, (c) => `\\${c}`)}%`;
}
