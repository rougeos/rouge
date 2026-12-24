// What an app gives back of its JavaScript heap when it has nothing to do. Two moments, one collection
// (docs/app-structure.md, "Its memory at rest"):
//
// - An app's rest (T1086): REST_MS without work, whatever its windows. V8 grows its young generation
//   while an app draws and never shrinks it while the app is still: of Tasks' 124 MB at rest, 55 MB
//   was that (docs/records/app-memory.md). See "An app at rest" below.
// - A kept app's last close (T541): RELEASE_AFTER_MS after its window's tree is released.
//
// ------------------------------------------------------------------ a kept app's last close
//
// A window's life leaves dead objects in the worker's heap, and V8 grows its young generation for
// them; with no window nothing allocates, so no collection comes, and the pages stay. Files' worker
// held 55 MB of heap pages after 60 closes with 13 MB of it alive (in use 115 to 123 MB of private
// memory; T541, job 15). So once the window's tree is released, the reconciler asks for one
// collection that gives pages back, RELEASE_AFTER_MS later, unless a launch, a window or the
// process's end comes first (an action, which asks no window, holds it only while it is handled).
// Files then holds 40 to 43 MB at rest over 60 closes (job 17, three rounds). The main thread's
// isolate (the launcher's, 7 MB, the same at every close) is left alone.
//
// Its price, as measured (job 17): a pause of about 8 ms, which runs only with no window open and
// is cancelled by a launch, so no frame is owed while it lasts. None was found on the next open
// (Files' command-line open, ten interleaved rounds at 2 and 4 CPUs, ordinary and
// windowless start, 90 to 190 opens in each case): after a collection it was 2.3 to 3.9 ms
// faster at the median than with none (4.2 to 6.1 ms at the 95th percentile), and an open that
// comes soon after a close, and so holds it, was within -0.1 to +2.5 ms of none at the median
// and -0.2 to +0.7 ms at the 95th. An earlier trial of in-process opens had shown +3.2 and +3.7 ms at the
// median in two rounds of three (-4.5 in the third), the young generation growing again.
// A full collection was tried and is not enough (job 18): it keeps the young generation's
// high-water size, so a kept app used hard between rests held 74 to 85 MB of heap pages at rest,
// where this one gives 8 MB.
//
// V8's collection is taken here and kept here: the flag that exposes it is set, the function is
// read from a context of its own, and the flag is put back. The app's own realm was made before,
// and a context it makes later is made after the flag is back, so its code never sees a `gc`.

import { performance } from "node:perf_hooks";
import { getHeapStatistics, setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { log } from "./platform.ts";

/** From the tree's release to the collection: the next frame's worth past the commit that took
 *  the window's content down, and short of a launch that follows a close at once (T541). */
export const RELEASE_AFTER_MS = 50;

/** An app is at rest once it has had no work for this long, and nobody was at its windows and nothing
 *  moved there for as long (T1086). The first change afterwards takes 2 to 3 ms longer after 15, 30
 *  or 60 s alike, and 15 s fits between two moves of our apps' clocks (docs/records/app-memory.md).
 *  `KIT_REST_MS` sets another for a check or a measurement, 0 for none. */
export const REST_MS = restLength(process.env.KIT_REST_MS);

function restLength(set: string | undefined): number {
  const ms = Number(set);
  return set && Number.isFinite(ms) && ms >= 0 ? ms : 15_000;
}

/** After the first one, a collection at rest is worth its pause once the heap has grown by this much
 *  since the last left it: a clock's minute leaves almost nothing. */
export const GROWN_BYTES = 4 * 1024 * 1024;

/** The same where nobody was at the windows since the last one: an app's clock draws again and again,
 *  and what a collection took from the young generation grows back each time (5 MB every 20 s in
 *  Tasks, which would be collected every 20 s all day). */
export const GROWN_ALONE_BYTES = 16 * 1024 * 1024;

/** What an app's thread may run of the time and still be at rest: a timer that wakes to see that
 *  there is nothing to do, not one that does something. */
export const RESTING_SHARE = 0.001;

/** V8's `gc` as its extension takes it: options naming the collection. */
export type Collect = (options: object) => void;

/** The collection that gives pages back (V8's last resort: a full one, its young generation
 *  shrunk to its least), and the plain full one asked where V8 refuses that. */
const LAST_RESORT = { type: "major", execution: "sync", flavor: "last-resort" };
const MAJOR = { type: "major", execution: "sync" };

let taken: Collect | null | undefined;
let timer: ReturnType<typeof setTimeout> | undefined;
let saidMajor = false;
/** The heap's pages as the last collection left them, in bytes, and when it was. */
let left = 0;
let collectedAt: number | undefined;

function collector(): Collect | null {
  if (taken !== undefined) return taken;
  try {
    setFlagsFromString("--expose-gc");
    taken = runInNewContext("gc") as Collect;
  } catch (e) {
    log(`[react] no collection for an app at rest: ${String((e as Error)?.message ?? e)}`);
    taken = null;
  } finally {
    setFlagsFromString("--no-expose-gc");
  }
  return taken;
}

/** One collection through `collect`; where it refuses the last-resort one (a later Node), a full
 *  one, said once (to the log, or to `say`). Returns how long it took, in ms. */
export function collectWith(collect: Collect, say: (line: string) => void = log): number {
  const t = performance.now();
  try {
    collect(LAST_RESORT);
  } catch (e) {
    if (!saidMajor) say(`[react] the last-resort collection was refused (${String((e as Error)?.message ?? e)}); an app at rest asks a full one instead`);
    saidMajor = true;
    collect(MAJOR);
  }
  return performance.now() - t;
}

const heapBytes = () => getHeapStatistics().total_heap_size;

/** One collection, if there is one to ask, with its time given to `done`. */
function collectNow(done: (ms: number) => void): void {
  const collect = collector();
  if (!collect) return;
  const ms = collectWith(collect);
  left = heapBytes();
  collectedAt = performance.now();
  done(ms);
}

/** The window's tree is released and no window is open: one collection after RELEASE_AFTER_MS,
 *  if `isAtRest` still says so then, with its time given to `done`. One is due at a time. */
export function releaseSoon(isAtRest: () => boolean, done: (ms: number) => void): void {
  if (timer) return;
  timer = setTimeout(() => {
    timer = undefined;
    if (isAtRest()) collectNow(done);
  }, RELEASE_AFTER_MS);
  timer.unref?.();
}

/** A launch, a window or the process's end came first: the collection due is not asked. Says
 *  whether one was due. */
export function cancelRelease(): boolean {
  if (!timer) return false;
  clearTimeout(timer);
  timer = undefined;
  return true;
}

// ------------------------------------------------------------------ an app at rest
//
// At rest is: for REST_MS no event for the app and no commit of its (`noteWork`), nothing under way
// (`isUnderWay`), a thread that ran next to nothing (RESTING_SHARE: a timer that works without a
// commit shows there), and from the backend, which alone sees them, no key, press, move or scroll at
// its windows and no motion in them (docs/protocol.md, `rest`). An app that commits every second is
// never at rest.
//
// The backend answers after every event it had before, and one more turn of the loop lets in what
// came meanwhile: an event that waits is work, and gives the collection up. Then one is asked, and
// none again until the app has worked and its heap has grown (GROWN_BYTES; GROWN_ALONE_BYTES where it
// worked by itself).
//
// An app at rest is not woken for this: one timer runs from its work until the rest is judged, and
// none after. While something else keeps it from resting, it is judged again once in REST_MS.

/** What the rest needs of the app and of the backend. */
export interface Rest {
  /** The app has said that work is under way (`setUnfinishedWork`). */
  readonly isUnderWay: () => boolean;
  /** Asks the backend for how long its windows have been still; `windowsQuiet` takes the answer. */
  readonly ask: (req: number) => void;
  /** One collection was asked; it took this long, in ms. */
  readonly done: (ms: number) => void;
  /** Hears each judgement, and what ended a rest of a second or more, for a check or a measurement. */
  readonly say: ((line: object) => void) | undefined;
}

let rest: Rest | undefined;
let restTimer: ReturnType<typeof setTimeout> | undefined;
let workedAt = 0;
/** What the thread had run when it last worked, or when it was last judged busy. */
let ranAt = performance.eventLoopUtilization();
let asked = 0;

/** From here on the app is collected at rest. */
export function collectAtRest(r: Rest): void {
  rest = r;
  noteWork("start");
}

/** The app got an event or made a commit (`by` names it): its rest begins again. */
export function noteWork(by: string): void {
  if (!rest || REST_MS === 0) return;
  const now = performance.now();
  if (rest.say && now - workedAt >= 1000) rest.say({ why: "worked", by, after: now - workedAt });
  workedAt = now;
  ranAt = performance.eventLoopUtilization();
  if (!restTimer) judgeIn(REST_MS);
}

/** The process is about to end. */
export function stopRest(): void {
  rest = undefined;
  clearTimeout(restTimer);
  restTimer = undefined;
}

function judgeIn(ms: number): void {
  restTimer = setTimeout(judge, ms);
  restTimer.unref?.();
}

function judge(): void {
  restTimer = undefined;
  if (!rest) return;
  const isDue = performance.now() - workedAt;
  if (isDue < REST_MS) return judgeIn(REST_MS - isDue);
  const grown = heapBytes() - left;
  if (grown < GROWN_BYTES) return rest.say?.({ why: "small", grown });
  const ran = performance.eventLoopUtilization(ranAt);
  const isBusy = ran.active > RESTING_SHARE * (ran.active + ran.idle);
  if (isBusy || rest.isUnderWay()) {
    rest.say?.({ why: isBusy ? "busy" : "under-way", ranMs: ran.active, ofMs: ran.active + ran.idle });
    ranAt = performance.eventLoopUtilization();
    return judgeIn(REST_MS);
  }
  rest.ask(++asked);
}

/** The backend's answer to `ask`: its windows have been still for `quiet` ms (always, if none). */
export function windowsQuiet(req: number, quiet: number | undefined): void {
  if (req !== asked || restTimer) return;
  if (quiet !== undefined && quiet < REST_MS) {
    rest?.say?.({ why: "windows", quiet });
    return judgeIn(REST_MS - quiet);
  }
  const isAlone = collectedAt !== undefined && (quiet === undefined || quiet > performance.now() - collectedAt);
  const grown = heapBytes() - left;
  if (isAlone && grown < GROWN_ALONE_BYTES) return rest?.say?.({ why: "small", grown });
  setImmediate(() => {
    if (!rest || restTimer) return;
    const from = heapBytes();
    const ran = performance.eventLoopUtilization(ranAt);
    collectNow(rest.done);
    rest.say?.({ why: "collected", from, left, ranMs: ran.active, ofMs: ran.active + ran.idle });
  });
}
