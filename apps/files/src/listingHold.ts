import { createContext, useContext, useLayoutEffect, type Dispatch, type SetStateAction } from "react";

/** The count of what holds back the window's own Paste and Select All, in a browser window. None in a
 *  dialog. */
export const ListingHoldContext = createContext<Dispatch<SetStateAction<number>> | undefined>(undefined);

/** While `isHeld`, the window's Paste and Select All are off, wherever the keyboard is. */
export function useHoldListing(isHeld: boolean) {
  const count = useContext(ListingHoldContext);
  useLayoutEffect(() => {
    if (!isHeld || !count) {
      return;
    }
    count(held => held + 1);
    return () => count(held => held - 1);
  }, [isHeld, count]);
}
