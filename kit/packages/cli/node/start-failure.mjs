// How a start that cannot load its app ends (T384): with one line that names the file and says
// why, and a failing exit code, never with a blank window that waits for ever.
//
// - `unreadable(file)`: why the launcher cannot read `file` (it does not exist, it is a folder, no
//   permission), or undefined when it can. Checked before any window opens.
// - `failStart(host, command, message, error)`, on the thread that loaded the app, once a window
//   may be open: the app's module failed while loading. It tells the launches that wait for the app
//   (T714), then writes the line, and ends the process
//   with status 1 through the native module (`exitNow`). Neither closing the window (the renderer
//   then ends the process with 0) nor a worker's `process.exit` (it ends only the worker) would
//   do, and in the worker model the launcher's thread, held in the drawing loop, runs no
//   JavaScript that could hear the worker's error (docs/threads.md, "When the app's worker ends").
//   The worker's own words for this are in launch.mjs (`APP_WORKER`).
import { closeSync, openSync, readSync, writeSync } from "node:fs";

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

export function failStart(host, command, message, error) {
  // Before the line, which may wait to be written, or not be written at all.
  host.appLoaded?.(false);
  try {
    // Written at once: a write to a pipe may be asynchronous, and nothing runs after `exitNow`.
    writeSync(2, `kit-react ${command}: ${message}: ${error?.stack ?? error}\n`);
  } finally {
    host.exitNow(1);
  }
}
