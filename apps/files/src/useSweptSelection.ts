import { useLayoutEffect, useState } from "react";

interface Sweep {
  readonly saved: readonly string[];
  readonly place: string;
  readonly keys: readonly string[];
}

export interface SweptSelection {
  /** What the list draws: the rows swept so far, else the saved selection. */
  readonly drawn: readonly string[];
  /** The button is still down. What acts on a selection waits: the saved one is not what is shown. */
  readonly isSweeping: boolean;
  readonly change: (keys: string[], isFinal?: boolean) => void;
}

/**
 * Selecting by dragging over the rows (T3182). Each step is only drawn, and the last one is saved.
 *
 * `place` is what the rows belong to, and undefined while nothing may be selected. A list that is
 * replaced under the pointer never says that its drag ended, so a sweep lasts only while its place
 * and the saved selection are the ones it began with.
 */
export function useSweptSelection(
  saved: readonly string[], place: string | undefined, save: (keys: string[]) => void,
): SweptSelection {
  const [sweep, setSweep] = useState<Sweep>();
  useLayoutEffect(() => () => setSweep(undefined), [saved, place]);
  const current = sweep?.saved === saved && sweep.place === place ? sweep : undefined;
  return {
    drawn: current?.keys ?? saved,
    isSweeping: !!current,
    change(keys, isFinal = true) {
      if (!isFinal) {
        if (place !== undefined) setSweep({ saved, place, keys });
        return;
      }
      try {
        save(keys);
      } finally {
        setSweep(undefined);
      }
    },
  };
}
