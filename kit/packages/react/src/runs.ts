// This run of the app, and the one before it that crashed (docs/app-structure.md, "After a crash";
// T2075). Only an app in its own unit has either: everywhere else nothing is known, and nothing is
// written.

import { existsSync, readFileSync, rmSync } from "node:fs";
import { readRecord, runsFolder, unitName, writeRecord } from "../node/runs.mjs";

export interface CrashedRun {
  /** The run that crashed: give it to `forgetCrash`. */
  readonly run: string;
  /** The `id`s of the windows that were open as it crashed, those the person had not closed. */
  readonly windows: readonly string[];
}

interface Run {
  readonly folder: string;
  readonly run: string;
  /** The ids as they were last written. */
  written: string;
  isClosing: boolean;
}

// One for the process's JavaScript thread, whichever copy of this module asks (as launch.ts has it).
const own = (): Run | undefined => ((globalThis as any).__kitRun ??= { is: ownRun() }).is;

function ownRun(): Run | undefined {
  const id = process.env.KIT_APP_ID;
  const run = process.env.INVOCATION_ID;
  const folder = runsFolder(process.env, id);
  if (!id || !run || !folder) return undefined;
  try {
    // A start from a terminal or a test inherits another unit's INVOCATION_ID: the group says which.
    if (!readFileSync("/proc/self/cgroup", "utf8").trimEnd().endsWith(`/${unitName(id)}`)) return undefined;
  } catch {
    return undefined;
  }
  return { folder, run, written: "[]", isClosing: false };
}

/** This run, as the app's unit names it. `undefined`: it has no unit of its own (a start from a
 *  terminal, a sandbox, another system), and a crash of it is never recorded. */
export function currentRun(): string | undefined {
  return own()?.run;
}

/**
 * The app's last run that crashed with a window open, until `forgetCrash`. `undefined`: none is known,
 * which is no word that none crashed. Only a fault in the program counts (SIGSEGV, SIGABRT and their
 * like): not a kill, the memory limit, an exit with a status, a quit or a sign-out.
 *
 * To offer its windows again, ask at a start that a person asked for (`activate` with `isByPress`),
 * and offer only those that the app's own data still has.
 */
export function crashedRun(): CrashedRun | undefined {
  const is = own();
  const record = is && readRecord(`${is.folder}/crash.json`);
  return record?.run === is?.run ? undefined : record;
}

/** The offer for `run` has been made: its record goes. A record of a later crash stays. */
export function forgetCrash(run: string): void {
  const is = own();
  if (is && readRecord(`${is.folder}/crash.json`)?.run === run) rmSync(`${is.folder}/crash.json`, { force: true });
}

/**
 * One window of the crashed `run` is no longer to be offered, because it came back in another way: it
 * leaves the record, and the others stay. With the last one the record goes.
 *
 * True: no crash offers `window` now, whichever way that came about. False: one still does. That is a
 * later crash with the same window open, which is left as it is, or a record that could not be read or
 * changed. It is kept in memory (the person's runtime folder), so a full disk does not refuse it; if it
 * cannot be written all the same, the whole record goes: an offer is lost, and none is wrong.
 */
export function forgetCrashedWindow(run: string, window: string): boolean {
  const is = own();
  if (!is) return true;
  const file = `${is.folder}/crash.json`;
  /** What the record says now; one that is there and cannot be read may offer it still. */
  const isOffered = () => readRecord(file)?.windows.includes(window) ?? existsSync(file);
  if (!isOffered()) return true;
  const record = readRecord(file);
  if (record?.run !== run) return false;
  writeRecord(is.folder, "crash.json", run, record.windows.filter((id: string) => id !== window));
  return !isOffered();
}

/** The `id`s of the windows that are open now (reconciler.ts): written when they differ. */
export function noteWindows(ids: readonly string[]): void {
  const is = own();
  const now = JSON.stringify(ids);
  if (!is || is.isClosing || is.written === now) return;
  // One that was refused has left no file, whatever was written before: the next commit writes again.
  is.written = writeRecord(is.folder, "run.json", is.run, ids) ? now : "";
}

/** The process has begun to close: an end from here on is no crash to offer anything after. */
export function endRun(): void {
  const is = own();
  if (!is) return;
  is.isClosing = true;
  rmSync(`${is.folder}/run.json`, { force: true });
}
