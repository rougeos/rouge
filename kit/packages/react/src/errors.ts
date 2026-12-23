// Errors that nothing catches: thrown from a timer, a promise or a socket's callback. They end the
// app's thread, and with no window open the process with it (docs/threads.md, "When the app's
// worker ends"). A program with several parts goes on instead, as a web page does: a timer of one
// part that throws each minute would otherwise take the whole desktop down each minute (T809,
// docs/proposals/desktop-program.md). Only the work of that callback is lost.
import { log } from "./platform.ts";

/** The same error is written once in this time. */
const SAID_AGAIN_MS = 60_000;
/** Errors remembered as said, so that a text that changes each time fills no memory. */
const MOST_SAID = 100;

// On the thread, not in the module: dev mode may load the module again.
const thread = globalThis as { __kitGoesOnAfterErrors?: boolean };

/** From now on, an error that nothing catches is written to the log and the thread goes on. */
export function goOnAfterErrors() {
  if (thread.__kitGoesOnAfterErrors) return;
  thread.__kitGoesOnAfterErrors = true;
  const said = new Map<string, number>();
  // A rejected promise that nothing handles arrives here too, with its own origin.
  process.on("uncaughtException", (e, origin) => {
    const error = String((e as Error)?.stack ?? e);
    const now = performance.now();
    if (now - (said.get(error) ?? -Infinity) < SAID_AGAIN_MS) return;
    if (said.size >= MOST_SAID) said.clear();
    said.set(error, now);
    log(JSON.stringify({ event: "app-error", origin, error, goesOn: true }));
  });
}

/** Whether the thread goes on after such an error; if not, it is about to end. */
export function goesOnAfterErrors(): boolean {
  return thread.__kitGoesOnAfterErrors === true;
}
