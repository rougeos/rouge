// The program that draws the locked screen (T2218; kit/docs/shell-surfaces.md, "The locked screen"): one
// surface a display, over the compositor's own cover. The compositor starts it with the session, tells it
// how the lock stands (lockLine.ts) and shows it only while it answers. It never has the password, and
// nothing about the lock depends on it: when it ends, hangs or draws nothing, the cover is what is seen.
//
// So an error is not caught here, unlike in the desktop's program: the framework ends this one on it, and
// the compositor starts it again.
import { render } from "@rouge-kit/react";
import { accounts, network, watch, type Source } from "@rouge-kit/system";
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

// Started again in the middle of a lock, its first picture is a whole one.
await Promise.race([
  Promise.all([read(accounts.list), read(network.state)]),
  new Promise(resolve => setTimeout(resolve, FIRST_READING_MS)),
]);
render(<LockProgram />);
