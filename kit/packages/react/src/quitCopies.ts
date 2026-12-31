// The order to quit copies of an app (T1151): the native end of `quit` in @rouge-kit/system, which
// is what an app calls. The desktop takes it from the system's Task Manager alone, at the person's
// press (desktop/compositor/protocols/rouge-quit-v1.xml).

import { loadHost, log } from "./platform.ts";

export type QuitWord = "asked" | "noWindow" | "refused" | "kept" | "done";
export type QuitFirst = "asked" | "noWindow" | "refused";
/** `answers`: whether the app of a copy that stays answers; undefined: the desktop does not say. */
type Kept = (copy: number, answers: boolean | undefined) => void;

interface Order {
  /** By the copy's place in the order; undefined until its first word. */
  readonly answers: (QuitFirst | undefined)[];
  readonly onKept: Kept | undefined;
  /** Gives the caller its answers, once. */
  settle: (() => void) | undefined;
}
// One for the process's JavaScript thread, whichever copy of this module asks (as launch.ts has it).
const quitting = (): { readonly orders: Map<number, Order>; last: number } => ((globalThis as any).__kitQuitting ??= { orders: new Map(), last: 0 });

/** Asks the windows of these copies, each the starts of its live units, to close. Call it at the
 *  person's press. `within`: how many milliseconds the desktop has to take it; past them every copy is
 *  `refused`. Each order stands by itself, with its own `onKept`, until the desktop says it is over. */
export function askToQuit(copies: readonly (readonly string[])[], within: number, onKept?: Kept): Promise<readonly QuitFirst[]> {
  const state = quitting();
  const req = ++state.last;
  return new Promise(resolve => {
    const answers: (QuitFirst | undefined)[] = copies.map(() => undefined);
    // (The native part answers by then; this is for one that never does.)
    const timer = setTimeout(() => answerQuitCopies(req, "done"), within + 500);
    const settle = () => {
      clearTimeout(timer);
      resolve(answers as QuitFirst[]);
    };
    state.orders.set(req, { answers, onKept, settle });
    try {
      loadHost().request(JSON.stringify({ op: "quitCopies", req, copies, within }));
    } catch (e) {
      log(`[react] the desktop could not be asked to quit: ${(e as Error)?.message ?? e}`);
      answerQuitCopies(req, "done");
    }
  });
}

/** The backend's `quitcopies`. */
export function answerQuitCopies(req: number, said: QuitWord, copy?: number, answers?: boolean): void {
  const { orders } = quitting();
  const order = orders.get(req);
  if (order === undefined) return;
  if (said === "kept") {
    if (copy !== undefined) order.onKept?.(copy, answers);
    return;
  }
  if (said === "asked" || said === "noWindow") {
    if (copy !== undefined) order.answers[copy] = said;
  } else {
    // Not taken, or over before each copy had its answer.
    order.answers.forEach((known, at) => (order.answers[at] = known ?? "refused"));
  }
  if (said === "done") orders.delete(req);
  if (order.answers.every(known => known !== undefined)) {
    order.settle?.();
    order.settle = undefined;
  }
}
