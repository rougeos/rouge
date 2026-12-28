// One tick at each minute of the wall clock, shared by all that follow it in a program (the menu bar's
// clock and battery, the locked screen's), so that it wakes once a minute and at no other time: one
// timer for the process, set to the next minute's start and set again when it fires, none while
// nothing listens.
//
// A limit, known: Node's timers run on the monotonic clock, which stands still while the machine
// sleeps. After a wake the next tick comes when the time left before the sleep has run out, so the
// clock may show the minute of the sleep for up to a minute. A line from the compositor when the
// screen comes back (its feed to the shell's pieces, T431) would end that for the bar; it is not there
// yet. The locked screen is told (T2218).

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
  const wait = MINUTE_MS - (Date.now() % MINUTE_MS) + SLACK_MS;
  timer = setTimeout(() => {
    timer = undefined;
    listeners.forEach((listener) => listener());
    if (listeners.size > 0) {
      schedule();
    }
  }, wait);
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
