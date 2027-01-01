// Tells what was there when a component first drew from what came later. What was there from the
// start comes with its surface, and only what is added afterwards has an entrance of its own: the
// column's notices, groups and empty line (noticeList.tsx, noticeGroup.tsx). As the prototype's.
//
// Known at the first render, and not from an effect after it: an entrance given to an element just
// after it is added is still played when no frame was drawn in between.
import { useEffect, useRef } from "react";

//
// Hook.
//

/** Whether a key, of those present now, came after the first render. One that leaves and comes back
 *  came later. */
export const useCameLater = <K>(present: readonly K[]): ((key: K) => boolean) => {
  const first = useRef<ReadonlySet<K> | undefined>(undefined);
  first.current ??= new Set(present);
  useEffect(() => {
    first.current = new Set(present.filter(key => first.current?.has(key)));
  });
  return key => !first.current?.has(key);
};
