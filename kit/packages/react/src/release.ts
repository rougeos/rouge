// What a kept app gives back of its JavaScript heap when its last window closes (T541;
// docs/app-structure.md, "An app that runs without a window").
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

import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { log } from "./platform.ts";

/** From the tree's release to the collection: the next frame's worth past the commit that took
 *  the window's content down, and short of a launch that follows a close at once (T541). */
export const RELEASE_AFTER_MS = 50;

/** V8's `gc` as its extension takes it: options naming the collection. */
export type Collect = (options: object) => void;

/** The collection that gives pages back (V8's last resort: a full one, its young generation
 *  shrunk to its least), and the plain full one asked where V8 refuses that. */
const LAST_RESORT = { type: "major", execution: "sync", flavor: "last-resort" };
const MAJOR = { type: "major", execution: "sync" };

let taken: Collect | null | undefined;
let timer: ReturnType<typeof setTimeout> | undefined;
let saidMajor = false;

function collector(): Collect | null {
  if (taken !== undefined) return taken;
  try {
    setFlagsFromString("--expose-gc");
    taken = runInNewContext("gc") as Collect;
  } catch (e) {
    log(`[react] no collection at a kept app's last close: ${String((e as Error)?.message ?? e)}`);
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
    if (!saidMajor) say(`[react] the last-resort collection was refused (${String((e as Error)?.message ?? e)}); a kept app's last close asks a full one instead`);
    saidMajor = true;
    collect(MAJOR);
  }
  return performance.now() - t;
}

/** The window's tree is released and no window is open: one collection after RELEASE_AFTER_MS,
 *  if `isAtRest` still says so then, with its time given to `done`. One is due at a time. */
export function releaseSoon(isAtRest: () => boolean, done: (ms: number) => void): void {
  if (timer) return;
  timer = setTimeout(() => {
    timer = undefined;
    if (!isAtRest()) return;
    const collect = collector();
    if (collect) done(collectWith(collect));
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
