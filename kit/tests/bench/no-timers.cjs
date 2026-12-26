// Loaded before an app by tests/bench/alone.py: a timer that repeats every second or more never runs, so
// that an app with a clock of its own has nothing to do for as long as the bench leaves it alone.
const repeat = globalThis.setInterval;
globalThis.setInterval = (run, ms, ...args) => {
  if (!(ms >= 1000)) return repeat(run, ms, ...args);
  const never = repeat(() => {}, 2 ** 31 - 1);
  never.unref();
  return never;
};
