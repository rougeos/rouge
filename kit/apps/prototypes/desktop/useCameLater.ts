// Tells what a component had at its first render from what came later. What was there from its start
// comes with it, as a whole or at once, and only what is added later has an entrance of its own: the
// column's notices (notificationCenter.tsx), and the column itself when the desktop opens with it
// (desktop.tsx).
//
// Known at the first render, and not from an effect after it: an entrance given to an element just
// after it is added is still played when no frame was drawn in between.
import { useEffect, useRef } from "react";

//
// Hook.
//

/** Whether a key, of those present now, came after the first render. One that leaves and comes back
 *  came later. */
export const useCameLater = (present: readonly string[]): ((key: string) => boolean) => {
  const first = useRef<ReadonlySet<string> | undefined>(undefined);
  first.current ??= new Set(present);
  useEffect(() => {
    first.current = new Set(present.filter(key => first.current?.has(key)));
  });
  return key => !first.current?.has(key);
};
