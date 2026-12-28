// Which windows of the app the desktop has forgotten (docs/app-structure.md, "Windows that are
// forgotten"; T1771): for an app that keeps a row for each of its windows, and is to know which rows
// nothing can ask for any more. The desktop's side is desktop/compositor/src/restore.rs, `held`.

import { loadHost, log } from "./platform.ts";

// One for the process's JavaScript thread, whichever copy of this module asks (as launch.ts has it).
interface Forgetting {
  /** Every `id` that this run of the app has given a window, or was told in a `restore`. */
  readonly known: Set<string>;
  /** The callers that wait for their answer, by request number. */
  readonly asked: Map<number, (held: readonly string[] | undefined) => void>;
  last: number;
}
const forgetting = (): Forgetting => ((globalThis as any).__kitForgetting ??= { known: new Set(), asked: new Map(), last: 0 });

/**
 * Which of the windows with these `ids` the desktop has forgotten: it will never ask for one of them in a
 * `restore` again, now or after any later start. `undefined`: nobody knows, and that is no reason to let
 * anything go. Ask again at the app's next start.
 *
 * Call it once the app has rendered. Read the `ids` from the app's rows before the call, so that a row made
 * meanwhile is not among them. An `id` that this run of the app has given a window, or was told to bring
 * back, never is. What the app is about to open and has rendered no `<Window>` for yet only it knows: leave
 * that out of what comes back, in the same turn in which the rows go.
 *
 * It says nothing of whether the app itself wants the window again: the desktop forgets the windows of an
 * app that was quit, or that ended by a fault, while the session went on.
 *
 * The answer takes a few seconds at the most, right after a sign-in. It is `undefined` at once at the
 * app's very first start, in a sandbox, on another desktop and on macOS.
 */
export function forgottenWindows(ids: readonly string[]): Promise<readonly string[] | undefined> {
  const f = forgetting();
  const req = ++f.last;
  const meant = [...new Set(ids)];
  return new Promise(resolve => {
    f.asked.set(req, held => {
      const kept = held && new Set(held);
      resolve(kept && meant.filter(id => !kept.has(id) && !f.known.has(id)));
    });
    try {
      loadHost().request(JSON.stringify({ op: "heldWindows", req }));
    } catch (e) {
      log(`[react] the desktop could not be asked which windows it has forgotten: ${(e as Error)?.message ?? e}`);
      answerHeldWindows(req, undefined);
    }
  });
}

/** The backend's `heldwindows`: the caller that asked has its answer, once. */
export function answerHeldWindows(req: number, held: readonly string[] | undefined): void {
  const { asked } = forgetting();
  const answer = asked.get(req);
  asked.delete(req);
  answer?.(held);
}

/** A window of the app has this `id`, or the app was told to bring it back. */
export function knowWindow(id: string): void {
  forgetting().known.add(id);
}
