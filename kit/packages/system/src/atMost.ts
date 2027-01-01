// At most so many things at once, in the order they asked (T3119). What waits is taken out by its
// signal. No dependencies: an app imports it as `@rouge-kit/system/at-most`.

/** Gives the place back. A second call does nothing. */
export type Done = () => void;

export interface AtMost {
  /** A place, once one of them is free: call what it gives when the work is over, whether it worked
   *  or not. Undefined, and no place taken, if `signal` aborts first or has aborted; an abort after
   *  that does not give the place back. */
  readonly take: (signal?: AbortSignal) => Promise<Done | undefined>;
}

export function atMost(limit: number): AtMost {
  if (!Number.isSafeInteger(limit) || limit < 1) throw new RangeError(`not a limit: ${limit}`);
  let taken = 0;
  /** In the order they asked. */
  const waiting = new Set<() => void>();
  const place = (): Done => {
    let isDone = false;
    return () => {
      if (isDone) return;
      isDone = true;
      const [next] = waiting;
      // Handed straight on, so that one who asks now cannot come before one who waits.
      if (next) next();
      else taken--;
    };
  };
  return {
    take: (signal) => new Promise((resolve) => {
      if (signal?.aborted) return resolve(undefined);
      if (taken < limit) {
        taken++;
        return resolve(place());
      }
      const turn = () => {
        waiting.delete(turn);
        signal?.removeEventListener("abort", leave);
        resolve(place());
      };
      const leave = () => {
        waiting.delete(turn);
        resolve(undefined);
      };
      waiting.add(turn);
      signal?.addEventListener("abort", leave, { once: true });
    }),
  };
}
