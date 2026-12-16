// How the Messages prototype writes times, in the manner of Messages on the Mac (English, and UTC
// so pictures are the same on every machine). No JSX: runs under plain Node for the tests.

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const DAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const DAY_S = 86400;

function clock(d: Date): string {
  const h = d.getUTCHours();
  const m = String(d.getUTCMinutes()).padStart(2, "0");
  return `${h % 12 === 0 ? 12 : h % 12}:${m} ${h < 12 ? "AM" : "PM"}`;
}

/** Whole days between the day of `seconds` and the day of `now` (0: the same day). */
function daysAgo(seconds: number, now: Date): number {
  const day = (s: number) => Math.floor(s / DAY_S);
  return day(now.getTime() / 1000) - day(seconds);
}

/** The time in the conversation list: the clock today, Yesterday, the weekday within a week,
 *  else the date as M/D/YY. */
export function listTime(seconds: number, now: Date): string {
  const d = new Date(seconds * 1000);
  const ago = daysAgo(seconds, now);
  if (ago <= 0) return clock(d);
  if (ago === 1) return "Yesterday";
  if (ago < 7) return DAYS[d.getUTCDay()]!;
  return `${d.getUTCMonth() + 1}/${d.getUTCDate()}/${String(d.getUTCFullYear()).slice(2)}`;
}

/** The time over a group of messages in the thread: Today 4:12 PM, Yesterday 9:03 AM, Monday
 *  9:03 AM within a week, else Mon, Jan 3 at 9:03 AM (with the year when it is not this one). */
export function stampTime(seconds: number, now: Date): string {
  const d = new Date(seconds * 1000);
  const ago = daysAgo(seconds, now);
  if (ago <= 0) return `Today ${clock(d)}`;
  if (ago === 1) return `Yesterday ${clock(d)}`;
  if (ago < 7) return `${DAYS[d.getUTCDay()]} ${clock(d)}`;
  const year = d.getUTCFullYear() !== now.getUTCFullYear() ? `, ${d.getUTCFullYear()}` : "";
  return `${DAYS[d.getUTCDay()]!.slice(0, 3)}, ${MONTHS[d.getUTCMonth()]} ${d.getUTCDate()}${year} at ${clock(d)}`;
}

/** A gap longer than this between two messages puts a time over the second. */
export const STAMP_GAP_S = 3600;

export interface ThreadMessage {
  id: number;
  mine: 0 | 1;
  body: string;
  at: number;
}

export interface ThreadRecord {
  id: string;
  mine: "yes" | "no" | "ink";
  body: string;
  stamp: string;
  hasStamp: boolean;
  /** `turn`: the first of a run from one side (more room above it); `same`: the run goes on. */
  gap: "turn" | "same";
  /** The accessible name: who wrote it, and what. */
  label: string;
  /** The newest message (room under it, above the field). */
  last: boolean;
}

/** The thread's rows: each message with its time when a gap comes before it, and its spacing. */
export function threadRecords(messages: readonly ThreadMessage[], now: Date, them: string, me = "You"): ThreadRecord[] {
  return messages.map((m, i) => {
    const prev = messages[i - 1];
    const hasStamp = !prev || m.at - prev.at > STAMP_GAP_S;
    return {
      id: String(m.id),
      mine: m.mine ? "yes" : "no",
      body: m.body,
      stamp: hasStamp ? stampTime(m.at, now) : "",
      hasStamp,
      gap: !prev || hasStamp || prev.mine !== m.mine ? "turn" : "same",
      label: `${m.mine ? me : them}: ${m.body}`,
      last: i === messages.length - 1,
    };
  });
}

/** A person's initials. */
export function initials(name: string): string {
  return name.split(/\s+/).filter(Boolean).map((w) => w[0]!.toUpperCase()).slice(0, 2).join("");
}
