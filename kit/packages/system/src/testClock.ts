// A clock that a test moves, for what takes a `Clock` (retry.ts).
import type { Clock } from "./retry.ts";

export interface TestClock extends Clock {
  /** Moves the time, and runs what comes due on the way in its order, what that adds included. What
   *  is async has not gone on when this returns. */
  readonly advance: (ms: number) => void;
  /** How long until each thing that waits, the soonest first. */
  readonly waiting: () => readonly number[];
}

export function testClock(): TestClock {
  let now = 0;
  const due = new Set<{ readonly at: number; readonly run: () => void }>();
  /** The soonest; of two at one time the one asked for first. */
  const soonest = () => [...due].sort((a, b) => a.at - b.at)[0];
  return {
    now: () => now,
    after: (ms, run) => {
      const one = { at: now + ms, run };
      due.add(one);
      return () => void due.delete(one);
    },
    advance: (ms) => {
      const end = now + ms;
      for (let one = soonest(); one !== undefined && one.at <= end; one = soonest()) {
        due.delete(one);
        now = one.at;
        one.run();
      }
      now = end;
    },
    waiting: () => [...due].map((one) => one.at - now).sort((a, b) => a - b),
  };
}
