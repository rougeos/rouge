// What a kept app gives back of its JavaScript heap when its last window closes (T541;
// docs/app-structure.md, "An app that runs without a window").
//
// A window's life leaves dead objects in the worker's heap; with no window nothing allocates, so
// no collection comes, and their pages stay. Files' worker held 55 MB of heap pages after 60
// closes with 13 MB of it alive, and 115 to 123 MB of private memory (T541, job 15). So once the
// window's tree is released, the reconciler asks for one full collection RELEASE_AFTER_MS later,
// unless a launch, a window or the process's end comes first (an action, which asks no window,
// holds it only while it is handled): Files then holds 52 MB at rest after 60 closes (58 to 61 MB
// with a quarter of them held by an open at once), for 4 ms of the worker's time with nothing to
// draw. The main thread's isolate (the launcher's, 7 MB, the same at every close) is left alone.
//
// A full collection, not V8's last resort (41 MB), on three things together (job 17): a weak sign
// that the next open came later after the last resort (+3.2 and +3.7 ms at the median in two
// rounds of three, -4.5 in the third; the worst of 15 opens does not tell the arms apart, they
// differ by 12 ms where none collects); a cause for it, the last resort shrinking the young
// generation to 256 kB for the next open to grow again, where a full one keeps its 12 MB; and half
// the pause (4.1 ms against 8). Its price is about 15 MB more at rest. It runs with no window open,
// so no frame is owed while it pauses the worker.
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

let collect: (() => void) | null | undefined;
let timer: ReturnType<typeof setTimeout> | undefined;

function collector(): (() => void) | null {
  if (collect !== undefined) return collect;
  try {
    setFlagsFromString("--expose-gc");
    collect = runInNewContext("gc") as () => void;
  } catch (e) {
    log(`[react] no collection at a kept app's last close: ${String((e as Error)?.message ?? e)}`);
    collect = null;
  } finally {
    setFlagsFromString("--no-expose-gc");
  }
  return collect;
}

/** The window's tree is released and no window is open: one full collection after
 *  RELEASE_AFTER_MS, if `isAtRest` still says so then, with its time in ms given to `done`. One is
 *  due at a time. */
export function releaseSoon(isAtRest: () => boolean, done: (ms: number) => void): void {
  if (timer) return;
  timer = setTimeout(() => {
    timer = undefined;
    if (!isAtRest()) return;
    const gc = collector();
    if (!gc) return;
    const t = performance.now();
    gc();
    done(performance.now() - t);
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
