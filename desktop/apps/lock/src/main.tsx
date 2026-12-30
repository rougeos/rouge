// The program that draws the locked screen (T2218; kit/docs/shell-surfaces.md, "The locked screen"): one
// surface a display, over the compositor's own cover. The compositor starts it with the session, tells it
// how the lock stands (lockLine.ts) and shows it only while it answers. It never has the password, and
// nothing about the lock depends on it: when it ends, hangs or draws nothing, the cover is what is seen.
//
// So an error is not caught here, unlike in the desktop's program: the framework ends this one on it, and
// the compositor starts it again.
import { render } from "@rouge-kit/react";
import { accounts, apps, keyboardLayouts, network, power, watch, type Source } from "@rouge-kit/system";
import { watchLock, type LockState } from "./lockLine.ts";
import { LockProgram } from "./lockProgram.tsx";

//
// Constants.
//

/** How long the first picture waits for what it says of the person and the computer. */
const FIRST_READING_MS = 500;

//
// Start.
//

/** Once `source` is read, or cannot be. It stays watched: the screen reads it from here on. */
const read = (source: Source<unknown>) => new Promise<void>(resolve => void watch(source, resolve));

/** What the compositor tells first, as soon as this program listens. */
const firstState = new Promise<LockState>(resolve => {
  const { now } = watchLock(resolve);
  if (now) {
    resolve(now);
  }
});

// Started again in the middle of a lock, its first picture is a whole one. At the sign-in screen nobody's
// account is read: the compositor says who there is.
await Promise.race([
  Promise.all([
    firstState.then(({ signIn }) => signIn ? undefined : read(accounts.list)),
    firstState.then(({ layouts }) => layouts && read(keyboardLayouts)),
    read(network.connection),
    // On battery the background stands still from its first picture, which the sign-in screen and the desktop that
    // it hands over to then have alike (T2765).
    read(power.battery),
  ]),
  new Promise(resolve => setTimeout(resolve, FIRST_READING_MS)),
]);
// The names of the apps are there before an app asks whether it is the person (useAskingName.ts). Nothing
// waits for them.
watch(apps.names, () => {});
render(<LockProgram />);
