// The order to quit copies of an app (T1151): the native end of `quit` in @rouge-kit/system, which
// is what an app calls. The desktop takes it from the system's Task Manager alone, at the person's
// press (desktop/compositor/protocols/rouge-quit-v1.xml).

import { loadHost, log } from "./platform.ts";

export type QuitWord = "asked" | "noWindow" | "refused" | "kept";
export type QuitFirst = "asked" | "noWindow" | "refused";

interface Order {
  /** By the copy's place in the order; undefined until its first word. */
  readonly answers: (QuitFirst | undefined)[];
  readonly answer: (answers: readonly QuitFirst[]) => void;
  readonly onKept: ((copy: number) => void) | undefined;
}
// One for the process's JavaScript thread, whichever copy of this module asks (as launch.ts has it).
const quitting = (): { order: (Order & { readonly req: number }) | undefined; last: number } =>
  ((globalThis as any).__kitQuitting ??= { order: undefined, last: 0 });

/** Asks the windows of these copies, each the starts of its live units, to close. Call it at the
 *  person's press. The desktop keeps one order of a program: this one takes the last one's place. */
export function askToQuit(copies: readonly (readonly string[])[], onKept?: (copy: number) => void): Promise<readonly QuitFirst[]> {
  const state = quitting();
  const req = ++state.last;
  return new Promise(answer => {
    const last = state.order;
    if (last?.answers.includes(undefined)) earlier().set(last.req, last);
    state.order = { req, answers: copies.map(() => undefined), answer, onKept };
    try {
      loadHost().request(JSON.stringify({ op: "quitCopies", req, copies }));
    } catch (e) {
      log(`[react] the desktop could not be asked to quit: ${(e as Error)?.message ?? e}`);
      answerQuitCopies(req, "refused");
    }
  });
}

// An order whose place was taken before its answers came: the desktop answers it first all the same.
const earlier = (): Map<number, Order> => ((globalThis as any).__kitQuitEarlier ??= new Map());

/** The backend's `quitcopies`. */
export function answerQuitCopies(req: number, said: QuitWord, copy?: number): void {
  const order = quitting().order?.req === req ? quitting().order : earlier().get(req);
  if (order === undefined) return;
  if (said === "kept") {
    if (copy !== undefined) order.onKept?.(copy);
    return;
  }
  if (said === "refused") {
    order.answers.forEach((known, at) => (order.answers[at] = known ?? "refused"));
  } else if (copy !== undefined) {
    order.answers[copy] = said;
  }
  if (order.answers.every(known => known !== undefined)) {
    earlier().delete(req);
    order.answer(order.answers as QuitFirst[]);
  }
}
