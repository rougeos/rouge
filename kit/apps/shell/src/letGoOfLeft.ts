// An app that is left with neither a window nor an icon is asked to go (leftStarts.ts has which are), once
// it has no work under way: that is waited for, however long. The work is watched only while one is left.
import type { AppRun } from "@rouge-kit/system";
import { leftStartsFinder, type LeftSeen, type Unseen } from "./leftStarts.ts";

//
// Types.
//

export interface LetGoDoing {
  readonly seen: () => LeftSeen;
  /** On the clock of `ToldApp.opening`. */
  readonly now: () => number;
  /** Calls `then` once, after `ms`; returns the way not to. */
  readonly after: (ms: number, then: () => void) => () => void;
  /** Tells which apps have work under way at each change, undefined while that is not known; returns the
   *  way to stop. */
  readonly watchWork: (listener: (apps: ReadonlySet<string> | undefined) => void) => () => void;
  readonly letGo: (run: AppRun) => void;
}

//
// The rules.
//

/** Gives the function to call at each change of what is seen. */
export function letGoOfLeft(doing: LetGoDoing): () => void {
  const find = leftStartsFinder();
  let unseen: readonly Unseen[] = [];
  /** Those that were asked to go: each once, until it is seen again. */
  const asked = new Set<string>();
  let atWork: ReadonlySet<string> | undefined;
  let stopWork: (() => void) | undefined;
  let forget: (() => void) | undefined;

  const waiting = () => unseen.filter(({ run, isLeft }) => isLeft && !asked.has(run.start));

  const settle = () => {
    for (const { run } of waiting()) {
      if (atWork?.has(run.id) === false) {
        asked.add(run.start);
        doing.letGo(run);
      }
    }
    if (waiting().length === 0) {
      stopWork?.();
      [stopWork, atWork] = [undefined, undefined];
    }
  };

  return function look() {
    forget?.();
    const found = find(doing.seen(), doing.now());
    forget = found.againInMs === undefined ? undefined : doing.after(found.againInMs, look);
    unseen = found.unseen;
    const isStill = new Set(unseen.map(({ run }) => run.start));
    [...asked].filter((start) => !isStill.has(start)).forEach((start) => asked.delete(start));

    if (waiting().length > 0) {
      stopWork ??= doing.watchWork((apps) => {
        atWork = apps;
        settle();
      });
    }
    settle();
  };
}
