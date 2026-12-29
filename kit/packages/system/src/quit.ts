// Asks running copies of an app to quit, so that each can still ask about what is not saved (T1151,
// D541): for the system's Task Manager. `forceQuit` is the other way, which asks nobody.
import { askToQuit } from "@rouge-kit/react/quit-copies";
import type { AppCopy } from "./appCopies.ts";
import { current, watch } from "./family.ts";
import { apps } from "./sources.ts";

/** `asked`: a window of the copy is asked to close; a copy that went is in `apps.copies` no more.
 *  `gone`: none of its units runs any more. `noWindow`: it runs and has no window that could ask, so
 *  only `forceQuit` ends it. `refused`: the desktop does not take it: no press of the person's, the
 *  screen is locked, the session is ending, or this app is not Task Manager. */
export type QuitAnswer = "asked" | "gone" | "noWindow" | "refused";

/** The most copies in one order. */
const MOST = 64;

/** The units that run as they are now; undefined: they cannot be read. */
function liveStarts(): Promise<ReadonlySet<string> | undefined> {
  return new Promise(resolve => {
    let unwatch: (() => void) | undefined;
    let isDone = false;
    const look = () => {
      const read = current(apps.copies);
      if (isDone || read.kind === "unknown") return;
      isDone = true;
      resolve(read.kind === "value" ? new Set(read.value.copies.flatMap(copy => copy.starts)) : undefined);
      // (Not from inside its own call.)
      queueMicrotask(() => unwatch?.());
    };
    unwatch = watch(apps.copies, look);
    look();
  });
}

/**
 * Asks these copies, as `apps.copies` gives them, to quit, and no other: not a later copy of the same
 * app. A copy is named by `starts`, the units of its launch that run, never by `start`.
 *
 * One call for one press of the person's: give a whole group at once, 64 copies at the most (more
 * are `refused`). The answers are in the order of `copies`. `onKept` is called for a copy whose
 * window stays some seconds with no question up: the person said no, or the app is still saving.
 * The next call takes this one's place: nothing more is said of this one's copies.
 */
export async function quit<C extends Pick<AppCopy, "starts">>(copies: readonly C[], onKept?: (copy: C) => void): Promise<readonly QuitAnswer[]> {
  const live = await liveStarts();
  if (live === undefined) return copies.map(() => "refused");
  const named = copies.map(copy => copy.starts.filter(start => live.has(start)));
  const sent = named.flatMap((starts, at) => (starts.length > 0 ? [at] : [])).slice(0, MOST);
  const answers: QuitAnswer[] = named.map(starts => (starts.length > 0 ? "refused" : "gone"));
  if (sent.length === 0) return answers;
  const said = await askToQuit(sent.map(at => named[at]!), at => onKept?.(copies[sent[at]!]!));
  // One that ended meanwhile has no window either.
  const after = said.includes("noWindow") ? await liveStarts() : undefined;
  said.forEach((word, i) => {
    const at = sent[i]!;
    answers[at] = word === "noWindow" && after !== undefined && !named[at]!.some(start => after.has(start)) ? "gone" : word;
  });
  return answers;
}
