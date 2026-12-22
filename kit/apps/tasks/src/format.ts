// How the Tasks app writes times, in the manner of the Messages prototype's list. Times are shown
// in a zone given as minutes east of UTC: the machine's own in the app, UTC on the canvas and in
// tests so pictures are the same everywhere. No JSX: runs under plain Node.
//
// Every word and every order of the parts is a message, so a language can say it its own way.
// The names of months and days and the clock are written here until formatting in the core
// (`fmt.date`, `fmt.time`, `fmt.relative`: the localization plan's stages 3 and 5) replaces them.
// The parts of a date go into a message as text, so that a year is not written as a number
// (2,026). These give text now, for the list's rows and the details' fields, which the app
// draws again when the clock moves.
import { plural, select, t, type Msg } from "@rouge-kit/intl";

const MONTHS: readonly Msg[] = [
  t({ context: "month" })`Jan`, t({ context: "month" })`Feb`, t({ context: "month" })`Mar`, t({ context: "month" })`Apr`,
  t({ context: "month" })`May`, t({ context: "month" })`Jun`, t({ context: "month" })`Jul`, t({ context: "month" })`Aug`,
  t({ context: "month" })`Sep`, t({ context: "month" })`Oct`, t({ context: "month" })`Nov`, t({ context: "month" })`Dec`,
];
const MONTH_NAMES: readonly Msg[] = [
  t`January`, t`February`, t`March`, t`April`, t`May`, t`June`, t`July`, t`August`, t`September`, t`October`, t`November`, t`December`,
];
const DAYS: readonly Msg[] = [t`Sunday`, t`Monday`, t`Tuesday`, t`Wednesday`, t`Thursday`, t`Friday`, t`Saturday`];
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
  const hour = String(h % 12 === 0 ? 12 : h % 12);
  const minute = String(d.getUTCMinutes()).padStart(2, "0");
  const half = h < 12 ? "am" : "pm";
  return t.string`${hour}:${minute} ${select(half, { am: "AM", other: "PM" })}`;
}

/** A month and a day, with the year when it is given: Dec 3, or Dec 3, 2026. */
function date(d: Date, isWithYear: boolean): string {
  const month = String(MONTHS[d.getUTCMonth()]);
  const day = String(d.getUTCDate());
  const year = String(d.getUTCFullYear());
  return isWithYear ? t.string`${month} ${day}, ${year}` : t.string`${month} ${day}`;
}

/** How long ago, for a list row: Just Now, 3 min ago within the hour, the clock today, Yesterday,
 *  the weekday within a week, else the date as M/D/YY. */
export function ago(seconds: number, now: Date, offset = 0): string {
  const nowS = Math.floor(now.getTime() / 1000);
  const diff = nowS - seconds;
  if (diff < 60) return t.string`Just now`;
  const minutes = Math.floor(diff / 60);
  if (diff < 3600) return t.string`${plural(minutes, { other: "# min ago" })}`;
  const d = wall(seconds, offset);
  const days = Math.floor((nowS + offset * 60) / DAY_S) - Math.floor((seconds + offset * 60) / DAY_S);
  if (days <= 0) return clock(d);
  if (days === 1) return t.string`Yesterday`;
  if (days < 7) return String(DAYS[d.getUTCDay()]);
  const month = String(d.getUTCMonth() + 1);
  const day = String(d.getUTCDate());
  const year = String(d.getUTCFullYear()).slice(2);
  return t.string({ note: "A short date: month/day/year, the year in two digits." })`${month}/${day}/${year}`;
}

/** A full time, for the details: Today at 4:12 PM, Yesterday at 9:03 AM, or Dec 3, 2026 at 11:20 AM. */
export function fullTime(seconds: number, now: Date, offset = 0): string {
  const d = wall(seconds, offset);
  const days = Math.floor((now.getTime() / 1000 + offset * 60) / DAY_S) - Math.floor((seconds + offset * 60) / DAY_S);
  const time = clock(d);
  if (days === 0) return t.string`Today at ${time}`;
  if (days === 1) return t.string`Yesterday at ${time}`;
  const day = date(d, true);
  return t.string`${day} at ${time}`;
}

/** A time in a task's log, as a list row writes it but always with the clock: Today 3:41 PM,
 *  Yesterday 9:03 AM, Dec 11 4:30 PM, or Dec 11, 2025 4:30 PM in another year. */
export function logTime(seconds: number, now: Date, offset = 0): string {
  const d = wall(seconds, offset);
  const n = wall(Math.floor(now.getTime() / 1000), offset);
  const days = Math.floor((now.getTime() / 1000 + offset * 60) / DAY_S) - Math.floor((seconds + offset * 60) / DAY_S);
  const time = clock(d);
  if (days === 0) return t.string({ context: "log" })`Today ${time}`;
  if (days === 1) return t.string({ context: "log" })`Yesterday ${time}`;
  const day = date(d, d.getUTCFullYear() !== n.getUTCFullYear());
  return t.string({ context: "log" })`${day} ${time}`;
}

/** A date with no time (the `created` field): Dec 3, 2026. */
export function fullDate(seconds: number): string {
  return date(new Date(seconds * 1000), true);
}

/** A day as a person reads it, for the reports (`2026-12-21`): Sunday, December 21, with the
 *  year when it is not the year of `now` in the zone (Sunday, December 21, 2025). */
export function dayTitle(day: string, now: Date, offset = 0): string {
  const d = new Date(`${day}T00:00:00Z`);
  const weekday = String(DAYS[d.getUTCDay()]);
  const month = String(MONTH_NAMES[d.getUTCMonth()]);
  const date = String(d.getUTCDate());
  const year = String(d.getUTCFullYear());
  const isThisYear = d.getUTCFullYear() === wall(Math.floor(now.getTime() / 1000), offset).getUTCFullYear();
  return isThisYear ? t.string`${weekday}, ${month} ${date}` : t.string`${weekday}, ${month} ${date}, ${year}`;
}

/** A LIKE pattern that matches `text` anywhere, with LIKE's own wildcards escaped (ESCAPE '\'). */
export function containsPattern(text: string): string {
  return `%${text.replace(/[\\%_]/g, (c) => `\\${c}`)}%`;
}
