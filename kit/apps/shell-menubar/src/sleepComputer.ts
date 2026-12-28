// Sleep, as the desktop does it (T2200): locked first, then asleep, so that the computer does not
// wake to an open screen.
import { askForLock, watchLocked } from "@rouge-kit/shell-feed";
import { suspendComputer, type SleepResult } from "@rouge-kit/system";

/** The longest wait for "locked". The order stands with the compositor, so it sleeps all the same. */
const LOCK_WAIT_MS = 3000;

function locked(): Promise<void> {
  return new Promise((resolve) => {
    const done = () => {
      clearTimeout(wait);
      stop();
      resolve();
    };
    const wait = setTimeout(done, LOCK_WAIT_MS);
    const { now, stop } = watchLocked((isLocked) => {
      if (isLocked) done();
    });
    if (now) done();
  });
}

/** Locks the screen and sleeps. Where the screen cannot be locked (no password can be checked), it
 *  sleeps as it is. For a press of the person's: the lock's order needs one. */
export async function sleepComputer(): Promise<SleepResult> {
  if (askForLock()) await locked();
  return suspendComputer();
}
