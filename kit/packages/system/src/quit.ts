// Asks running copies of an app to quit, so that each can still ask about what is not saved (T1151,
// D541): for the system's Task Manager. `forceQuit` is the other way, which asks nobody.
import { askToQuit } from "@rouge-kit/react/quit-copies";
import type { AppCopy } from "./appCopies.ts";
import { current, watch } from "./family.ts";
import { apps } from "./sources.ts";

/** `asked`: a window of the copy is asked to close, now or once the question it has open is answered;
 *  a copy that went is in `apps.copies` no more. `gone`: none of its units runs any more. `noWindow`:
 *  it runs and has no window that could ask, so only `forceQuit` ends it. `refused`: the desktop does
 *  not take it: no press of the person's, the screen is locked, the session is ending, this app is
 *  not Task Manager, or nothing answered in time. */
export type QuitAnswer = "asked" | "gone" | "noWindow" | "refused";

/** Whether the app of a copy that is still open answers (T2656). `notAnswering`: it hangs, and only
 *  `forceQuit` ends it unless it goes on; an app that is paused as memory runs out is not. `unknown`:
 *  the desktop does not say, as an older one. */
export type QuitAnswering = "answering" | "notAnswering" | "unknown";

/** The most copies in one order, and the most units that they have between them (the desktop's). */
const COPIES_MOST = 64;
const STARTS_MOST = 256;
/** The longest one call takes: what is done later than this is not what the person pressed for. */
const WITHIN_MS = 3000;

/** The copies as they are now; undefined: they cannot be read, or were not by `until`. */
function copiesNow(until: number): Promise<readonly AppCopy[] | undefined> {
  return new Promise(resolve => {
    let unwatch: (() => void) | undefined;
    let isDone = false;
    const end = (copies: readonly AppCopy[] | undefined) => {
      if (isDone) return;
      isDone = true;
      clearTimeout(timer);
      resolve(copies);
      // (Not from inside its own call.)
      queueMicrotask(() => unwatch?.());
    };
    const look = () => {
      const read = current(apps.copies);
      if (read.kind !== "unknown") end(read.kind === "value" ? read.value.copies : undefined);
    };
    const timer = setTimeout(() => end(undefined), Math.max(0, until - Date.now()));
    unwatch = watch(apps.copies, look);
    look();
  });
}

/** The units that run now of the launch that `chosen` was read of: it may have gained one since, as a
 *  sandbox's joins it, and lost one. A later launch of the app has none of them. */
function startsNow(chosen: Partial<Pick<AppCopy, "start">> & Pick<AppCopy, "starts">, now: readonly AppCopy[]): readonly string[] {
  const its = new Set(chosen.start === undefined ? chosen.starts : [chosen.start, ...chosen.starts]);
  const found = now.filter(copy => its.has(copy.start) || copy.starts.some(start => its.has(start)));
  return [...new Set(found.flatMap(copy => copy.starts))];
}

/**
 * Asks these copies, as `apps.copies` gives them, to quit, and no other: not a later copy of the same
 * app. Each is looked up as it is now, by any unit or `start` they have in common.
 *
 * One call for one press of the person's: give a whole group at once, 64 copies at the most (more
 * are `refused`). The answers are in the order of `copies`, within about 3 seconds. `onKept` is
 * called for a copy that stays open: its window stands some seconds with no question up (the person
 * said no, or the app is still saving), or its app does not answer, which is said as soon as the
 * desktop knows it. It is called again for that copy when whether it answers changes, so the last
 * call counts. A later call for another copy leaves this one's as it is.
 */
export async function quit<C extends Pick<AppCopy, "starts"> & Partial<Pick<AppCopy, "start">>>(
  copies: readonly C[], onKept?: (copy: C, answering: QuitAnswering) => void,
): Promise<readonly QuitAnswer[]> {
  const until = Date.now() + WITHIN_MS;
  const now = await copiesNow(until);
  if (now === undefined) return copies.map(() => "refused");
  const named = copies.map(copy => startsNow(copy, now));
  const answers: QuitAnswer[] = named.map(starts => (starts.length > 0 ? "refused" : "gone"));
  const sent: number[] = [];
  let units = 0;
  named.forEach((starts, at) => {
    if (starts.length === 0 || sent.length === COPIES_MOST || units + starts.length > STARTS_MOST) return;
    sent.push(at);
    units += starts.length;
  });
  const left = until - Date.now();
  if (sent.length === 0 || left <= 0) return answers;
  const said = await askToQuit(sent.map(at => named[at]!), left, (at, answers) =>
    onKept?.(copies[sent[at]!]!, answers === undefined ? "unknown" : answers ? "answering" : "notAnswering"));
  // One that ended meanwhile has no window either.
  const after = said.includes("noWindow") ? await copiesNow(until) : undefined;
  said.forEach((word, i) => {
    const at = sent[i]!;
    const runs = after?.some(copy => copy.starts.some(start => named[at]!.includes(start)));
    answers[at] = word === "noWindow" && runs === false ? "gone" : word;
  });
  return answers;
}
