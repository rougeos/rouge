// The compositor's line to this program (T2218; desktop/compositor/src/lock_program.rs says all of it).
// It tells the lock's whole state at each change, how many characters are typed and never which. This
// program says that it has drawn a state, and that its button for Return was pressed. There is no word
// that opens the screen, here or there. Between the states it tells what a key for the volume or a light
// has just made of it (T2219).
//
// A line that is not understood is left out, and nothing is drawn for it: the compositor then has no
// answer, and shows its cover. What the line says is never written to a log.
import { writeSync } from "node:fs";
import { Socket } from "node:net";
import { log, shellLock } from "@rouge-kit/react/platform";
import type { SystemChange } from "@rouge-kit/shell-menubar/overlay";

//
// Types.
//

const STAGES = ["open", "locking", "locked", "opening"] as const;
const CHECKS = ["ready", "checking", "wrong", "wait", "cannot"] as const;

export type LockStage = (typeof STAGES)[number];

const STARTS = ["sleep", "restart", "shutDown"] as const;
const LEAVES = ["asks", "goes", "work", "people", "failed"] as const;
const WORDS = ["up", "down", "left", "right", "tab", "backtab", "return"] as const;

/** What can be started here without the password: the compositor's whole list. */
export type LockStart = (typeof STARTS)[number];

/** What was started here. `asks`: the question before apps are closed; `goes`: it is being done; the others
 *  say why it came to nothing. */
export interface LockLeave {
  readonly what: LockStart;
  readonly is: (typeof LEAVES)[number];
  /** Apps were asked to close before it came to nothing. */
  readonly hasClosed: boolean;
}

/** A key that is this program's, as it has a menu, a question or the bar; and that the menu, or the bar, has
 *  no keys any more. */
export type LockKey = (typeof WORDS)[number] | "menuClosed" | "barClosed";

/** How the password stands. `wait`: it was not checked, as `until` was still to come, or, with none, as
 *  the service is busy with another check; `cannot`: not now, by nothing the person did. */
export type LockCheck = (typeof CHECKS)[number];

export interface LockState {
  /** The state's number, for `sayDrawn`. */
  readonly number: number;
  readonly stage: LockStage;
  /** Nobody sees it, or the computer goes to sleep: the finished picture, with no time in it, and then
   *  nothing more. */
  readonly isResting: boolean;
  /** The displays, by name: the main one first, which has the time and the person. */
  readonly screens: readonly string[];
  readonly typed: number;
  readonly isCapsLockOn: boolean;
  /** What the keyboard types with, by its name in the keyboard's data: "English (US)". */
  readonly layout: string;
  readonly check: LockCheck;
  /** When the next password can be tried, in seconds since the computer started, its sleeps included. One
   *  that is past is a wait that is over: no line comes for that. */
  readonly until: number | undefined;
  readonly leave: LockLeave | undefined;
}

//
// Constants.
//

const VERSION = 1;

//
// The line.
//

const listeners = new Set<(state: LockState) => void>();
const levelListeners = new Set<(change: SystemChange) => void>();
const keyListeners = new Set<(key: LockKey) => void>();
let state: LockState | undefined;
let isOpened = false;

const isCount = (v: unknown): v is number => typeof v === "number" && Number.isSafeInteger(v) && v >= 0;

/** What a state says was started here; undefined for nothing, or what is not understood. */
function leaveOf(value: unknown): LockLeave | undefined {
  const { what, is, closed } = (value !== null && typeof value === "object" ? value : {}) as Record<string, unknown>;
  const isWhat = STARTS.find(s => s === what);
  const isIs = LEAVES.find(l => l === is);
  return isWhat !== undefined && isIs !== undefined ? { what: isWhat, is: isIs, hasClosed: closed === true } : undefined;
}

function keyOf({ key, menu, bar }: Record<string, unknown>): LockKey | undefined {
  return menu === "closed" ? "menuClosed" : bar === "closed" ? "barClosed" : WORDS.find(w => w === key);
}

/** The state that a line tells; undefined for one that tells none. */
function stateOf(line: Record<string, unknown>): LockState | undefined {
  const { n, stage, rests, screens, typed, caps, layout, check, until, leave } = line;
  const isStage = STAGES.find(s => s === stage);
  const isCheck = CHECKS.find(c => c === check);
  const isWhole = isCount(n) && isStage !== undefined && isCheck !== undefined && typeof rests === "boolean" && typeof caps === "boolean" && typeof layout === "string"
    && isCount(typed) && (until === null || isCount(until)) && Array.isArray(screens) && screens.length > 0 && screens.every(s => typeof s === "string");
  return isWhole ? { number: n, stage: isStage, isResting: rests, screens, typed, isCapsLockOn: caps, layout, check: isCheck, until: until ?? undefined, leave: leaveOf(leave) } : undefined;
}

/** What a line says of a level, from 0 to 10,000; undefined for one that says nothing of it. */
function changeOf({ level: kind, at, muted }: Record<string, unknown>): SystemChange | undefined {
  if (!isCount(at) || at > 10_000 || typeof muted !== "boolean") {
    return undefined;
  }
  const level = at / 10_000;
  return kind === "volume" ? { kind, level, isMuted: muted } : kind === "brightness" || kind === "keyboard" ? { kind, level } : undefined;
}

function openLine(): void {
  const fd = shellLock();
  if (isOpened || fd === undefined) {
    return;
  }
  isOpened = true;
  const socket = new Socket({ fd, readable: true, writable: false });
  let pending = "";
  let isKnown = false;
  const read = (text: string) => {
    let line: unknown;
    try {
      line = JSON.parse(text);
    } catch {
      return;
    }
    if (line === null || typeof line !== "object") {
      return;
    }
    if ("lock" in line) {
      isKnown = line.lock === VERSION;
      if (!isKnown) {
        log(`[lock] the compositor's line is of another version than ${VERSION}: nothing is drawn, and it shows its cover`);
      }
    }
    const next = isKnown ? stateOf(line as Record<string, unknown>) : undefined;
    if (next) {
      state = next;
      listeners.forEach(listener => listener(next));
    }
    const change = isKnown ? changeOf(line as Record<string, unknown>) : undefined;
    if (change) {
      levelListeners.forEach(listener => listener(change));
    }
    const key = isKnown ? keyOf(line as Record<string, unknown>) : undefined;
    if (key) {
      keyListeners.forEach(listener => listener(key));
    }
  };
  socket.setEncoding("utf8");
  socket.on("data", (chunk: string) => {
    const lines = (pending + chunk).split("\n");
    pending = lines.pop()!;
    lines.forEach(read);
  });
  // The compositor ends this program, or is gone itself.
  socket.on("error", () => {});
}

/** The lock as it is now (undefined: nothing told yet), and each change of it; returns the way to stop. */
export function watchLock(listener: (state: LockState) => void): { readonly now: LockState | undefined; readonly stop: () => void } {
  openLine();
  listeners.add(listener);
  return { now: state, stop: () => listeners.delete(listener) };
}

/** Each time a key has changed a level, as it stands then (an event, not a state); returns the way to stop. */
export function watchLevel(listener: (change: SystemChange) => void): () => void {
  openLine();
  levelListeners.add(listener);
  return () => levelListeners.delete(listener);
}

/** Each key that is this program's, in order; returns the way to stop. */
export function watchKeys(listener: (key: LockKey) => void): () => void {
  openLine();
  keyListeners.add(listener);
  return () => keyListeners.delete(listener);
}

function say(line: object): void {
  const fd = shellLock();
  if (fd === undefined) {
    return;
  }
  try {
    writeSync(fd, `${JSON.stringify(line)}\n`);
  } catch (e) {
    log(`[lock] the compositor could not be told: ${(e as Error).message}`);
  }
}

/** The pictures of a state are with the compositor, on every display. */
export const sayDrawn = (number: number): void => say({ drawn: number });

/** Return, by the pointer: it counts once for a press on this program that the compositor saw. */
export const askForCheck = (): void => say({ submit: "now" });

/** A menu of the bar opened or closed. The keys are its own while it is open; an opening that no press led to
 *  is answered with `menuClosed`. */
export const sayMenu = (isOpen: boolean): void => say({ menu: isOpen ? "open" : "closed" });

/** The bar's last stop was passed: the keys are the field's again. */
export const leaveBar = (): void => say({ bar: "closed" });

/** Sleep, Restart or Shut Down: it counts once for a press, and so does yes. */
export const askToStart = (what: LockStart): void => say({ start: what });
export const answer = (isYes: boolean): void => say({ answer: isYes ? "yes" : "no" });
