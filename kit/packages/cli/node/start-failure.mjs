// How a start that cannot load its app ends (T384): with one line that names the file and says
// why, and a failing exit code, never with a blank window that waits for ever.
//
// - `unreadable(file)`: why the launcher cannot read `file` (it does not exist, it is a folder, no
//   permission), or undefined when it can. Checked before any window opens.
// - `failStart(message, error)`, in the app's worker thread: the app's module failed while
//   loading. The launcher's thread is held in the drawing loop and runs no JavaScript, so it
//   cannot hear the worker's error (docs/threads.md, "When the app's worker ends"): the worker
//   writes the line itself, marks the start failed in the flag the launcher reads when the loop
//   returns (`workerData.failed`, shared memory), and closes the window.
import { workerData } from "node:worker_threads";
import { closeSync, openSync, readSync, writeSync } from "node:fs";
import { createRequire } from "node:module";

/** The prefix of every line that ends a start: `kit-react start: ` or `kit-react dev: `. */
export const failurePrefix = (command) => `kit-react ${command}: `;

export function unreadable(file) {
  let fd;
  try {
    fd = openSync(file, "r");
    readSync(fd, Buffer.alloc(1), 0, 1, 0); // a folder opens, and fails here
    return undefined;
  } catch (e) {
    const why = { ENOENT: "it does not exist", EISDIR: "it is a folder", EACCES: "no permission to read it" }[e.code];
    return why ?? e.message;
  } finally {
    if (fd !== undefined) closeSync(fd);
  }
}

// How often the worker asks the window to close until the drawing loop has ended: a request made
// before the window exists is dropped by the native module (its `quit` has no window to close).
const QUIT_EVERY_MS = 20;

export function failStart(message, error) {
  writeSync(2, `${failurePrefix(workerData.command)}${message}: ${error?.stack ?? error}\n`);
  Atomics.store(new Int32Array(workerData.failed), 0, 1);
  const host = createRequire(import.meta.url)(process.env.KIT_ADDON);
  host.quit();
  setInterval(() => host.quit(), QUIT_EVERY_MS);
}
