// The record of a run that crashed (docs/app-structure.md, "After a crash"; T2075), as its two
// writers have it: the app while it runs (src/runs.ts), and its unit as it stops
// (`kit-react did-not-start`). Both write under the app's own id in the person's runtime folder, and
// only window ids: no path, title or text. It is gone with the session.
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";

/** The most windows a record names, and the longest `id` in it, in bytes: over either, no record. */
export const MOST_WINDOWS = 64;
export const MOST_ID_BYTES = 128;

/** The signals of a fault in the program itself. KILL is not one: our Force Quit and the memory
 *  guard end an app with it. */
const FAULTS = new Set(["SEGV", "ABRT", "BUS", "ILL", "FPE", "TRAP", "SYS"]);

/** The app's folder for the record; none without a runtime folder, or for what is no app's id. */
export function runsFolder(env, id) {
  const runtime = env.XDG_RUNTIME_DIR;
  if (!runtime?.startsWith("/") || !/^[A-Za-z0-9_-]+(\.[A-Za-z0-9_-]+)+$/.test(id ?? "")) return undefined;
  return `${runtime}/kit-runs/${id}`;
}

/** The name of the app's own unit, as the image and `service-files` name it (kit_core::launch). */
export function unitName(id) {
  const escaped = [...Buffer.from(id)].map((byte, i) => {
    const c = String.fromCharCode(byte);
    return /[A-Za-z0-9:_]/.test(c) || (c === "." && i > 0) ? c : `\\x${byte.toString(16).padStart(2, "0")}`;
  });
  return `app-${escaped.join("")}.service`;
}

const isId = id => typeof id === "string" && Buffer.byteLength(id) <= MOST_ID_BYTES;
const isWindows = all => Array.isArray(all) && all.length > 0 && all.length <= MOST_WINDOWS && all.every(isId);

/** `{ run, windows }` as `file` has it; none when it is not there, or is not one. */
export function readRecord(file) {
  try {
    const { run, windows } = JSON.parse(readFileSync(file, "utf8"));
    return typeof run === "string" && run !== "" && isWindows(windows) ? { run, windows } : undefined;
  } catch {
    return undefined;
  }
}

/** `folder`'s file `name` is this record, written whole; with no window, or too many, it is removed.
 *  A record that cannot be written leaves none: an older one would name windows that have closed. False:
 *  it could not be done, and is to be tried again. */
export function writeRecord(folder, name, run, windows) {
  const file = `${folder}/${name}`;
  try {
    if (!isWindows(windows)) {
      rmSync(file, { force: true });
      return true;
    }
    mkdirSync(folder, { recursive: true, mode: 0o700 });
    writeFileSync(`${file}.new`, JSON.stringify({ run, windows }), { mode: 0o600 });
    renameSync(`${file}.new`, file);
    return true;
  } catch {
    try {
      rmSync(file, { force: true });
    } catch {
      // A folder that nothing can be done in: the next write tries again.
    }
    return false;
  }
}

/** Run by the app's unit as it stops, with the manager's account of the end in `env`. The run has
 *  crashed when a fault's signal ended it and it had not begun to close (it removes its own record
 *  as it does). Anything else, or anything unsure, records nothing and leaves an earlier crash. */
export function recordCrash(env, id) {
  const { SERVICE_RESULT: result, EXIT_STATUS: status, INVOCATION_ID: run } = env;
  if ((result !== "core-dump" && result !== "signal") || !FAULTS.has(status) || !run) return;
  const folder = runsFolder(env, id);
  const was = folder && readRecord(`${folder}/run.json`);
  if (was?.run === run) writeRecord(folder, "crash.json", run, was.windows);
}
