// The last sleeps, from the system's record of them (T3225; specs/22-sleep-and-power.md, 12.6):
// a file that every program of the computer may read and that is replaced whole after each sleep,
// so it is read in the app's own process and followed, with no helper. A sandboxed app has no such
// folder: `noService`.
//
// A line: `v=1 from=<s> to=<s> end=woke level=81,79 energy_uwh=… mains=0,0 by=… why=…`, each pair
// before and after, each value empty where it is not known. A key that is not known is passed over;
// a line that cannot be read is left out, and the others stand.
import { followStateFile } from "./stateFile.ts";

/** Where the record is; the testing stand-in names another file here. */
export const sleepRecord = { file: "/run/rouge/sleep/history" };
/** The record keeps 100 lines of well under 200 bytes. */
const MAX_BYTES = 64 * 1024;
/** A clock that moves back by no more than this is the usual correction. */
const CLOCK_SLACK_MS = 60_000;

/** One sleep of the computer. */
export interface SleepRecord {
  /** When it went to sleep, in milliseconds since 1970, as `Date.now()` counts. */
  readonly from: number;
  /** When it woke; undefined for one that never came back, and where the clock was set back while
   *  it slept. */
  readonly to: number | undefined;
  /** `woke`; `failed`: it was refused and did not sleep; `lost`: it never came back (the battery ran
   *  out, or the power button was held). */
  readonly end: "woke" | "failed" | "lost";
  /** The level, 0 to 100, going to sleep and on waking; undefined with no battery, or where it did
   *  not say. */
  readonly levelBefore: number | undefined;
  readonly levelAfter: number | undefined;
  /** Whether it was on mains power; true on a computer with no battery. */
  readonly isOnMainsBefore: boolean | undefined;
  readonly isOnMainsAfter: boolean | undefined;
}

const ENDS: readonly SleepRecord["end"][] = ["woke", "failed", "lost"];

function secondsOf(text: string | undefined): number | undefined {
  return text !== undefined && /^\d{1,12}$/.test(text) ? Number(text) * 1000 : undefined;
}

function pairOf<T>(text: string | undefined, read: (half: string) => T | undefined): readonly [T | undefined, T | undefined] {
  const [before = "", after = ""] = (text ?? "").split(",");
  return [read(before), read(after)];
}

const levelOf = (half: string) => (/^\d{1,3}$/.test(half) && Number(half) <= 100 ? Number(half) : undefined);
const mainsOf = (half: string) => (half === "1" ? true : half === "0" ? false : undefined);

function readLine(line: string): SleepRecord | undefined {
  const words = new Map(line.split(" ").flatMap((word): [string, string][] => {
    const at = word.indexOf("=");
    return at < 0 ? [] : [[word.slice(0, at), word.slice(at + 1)]];
  }));
  const from = secondsOf(words.get("from"));
  const end = ENDS.find((e) => e === words.get("end"));
  if (words.get("v") !== "1" || from === undefined || end === undefined) return undefined;
  const to = secondsOf(words.get("to"));
  const [levelBefore, levelAfter] = pairOf(words.get("level"), levelOf);
  const [isOnMainsBefore, isOnMainsAfter] = pairOf(words.get("mains"), mainsOf);
  return {
    from, to: to !== undefined && to >= from ? to : undefined, end, levelBefore, levelAfter, isOnMainsBefore, isOnMainsAfter,
  };
}

/** The record's sleeps, the oldest first. One from before the clock was set back, at a time that a
 *  later sleep says again, is left out, and so is one from after `now`. */
export function readSleepHistory(text: string, now: number): readonly SleepRecord[] {
  const sleeps: SleepRecord[] = [];
  let next = now + CLOCK_SLACK_MS;
  for (const line of text.split("\n").reverse()) {
    const sleep = readLine(line);
    if (sleep === undefined || sleep.from > next) continue;
    sleeps.push(sleep);
    next = sleep.from;
  }
  return sleeps.reverse();
}

export function observeSleeps(onValue: (sleeps: readonly SleepRecord[]) => void, onNoService: () => void, onUnknown: () => void): () => void {
  const followed = followStateFile<readonly SleepRecord[]>(
    { file: sleepRecord.file, maxBytes: MAX_BYTES, read: (text) => readSleepHistory(text, Date.now()), whenAbsent: [] },
    onValue, onNoService, onUnknown,
  );
  return followed.end;
}
