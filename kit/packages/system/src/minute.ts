// One tick at each minute of the wall clock, shared by all that follow it in a program (the menu bar's
// clock, the locked screen's), so that it wakes once a minute and at no other time: one
// timer for the process, set to the next minute's start and set again when it fires, none while
// nothing listens.
//
// Node's timers run on the monotonic clock, which stands still while the machine sleeps: after a wake
// the next tick would come when the time left before the sleep has run out. So a program that is told
// of a wake calls `lookAtClock`: the desktop's is, by the compositor (`watchWakes`, desktop/apps/shell-feed;
// T1866). The locked screen's listens anew as it is seen again (T2218).

//
// Constants.
//

const MINUTE_MS = 60_000;

/** After the minute's start, so that a timer that fires a little early still reads the new
 *  minute. */
const SLACK_MS = 50;

//
// The tick.
//

const listeners = new Set<() => void>();
let timer: ReturnType<typeof setTimeout> | undefined;

function schedule(): void {
  timer = setTimeout(lookAtClock, MINUTE_MS - (Date.now() % MINUTE_MS) + SLACK_MS);
}

/** A tick now, and the next one at the next minute's start: for a program that is told that the computer
 *  woke. A listener may be called in a minute that it has seen. */
export function lookAtClock(): void {
  clearTimeout(timer);
  timer = undefined;
  listeners.forEach((listener) => listener());
  if (listeners.size > 0 && timer === undefined) {
    schedule();
  }
}

/** Calls `listener` at the start of each minute until the returned function is called. */
export function onMinute(listener: () => void): () => void {
  listeners.add(listener);
  if (timer === undefined) {
    schedule();
  }
  return () => {
    listeners.delete(listener);
    if (listeners.size === 0 && timer !== undefined) {
      clearTimeout(timer);
      timer = undefined;
    }
  };
}
