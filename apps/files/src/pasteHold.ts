import { createContext, useContext, useLayoutEffect, type Dispatch, type SetStateAction } from "react";

/** The count of what holds the window's Paste back, in a browser window. None in a dialog. */
export const PasteHoldContext = createContext<Dispatch<SetStateAction<number>> | undefined>(undefined);

/** While `isHeld`, the window's Paste is off, wherever the keyboard is. */
export function useHoldPaste(isHeld: boolean) {
  const count = useContext(PasteHoldContext);
  useLayoutEffect(() => {
    if (!isHeld || !count) {
      return;
    }
    count(held => held + 1);
    return () => count(held => held - 1);
  }, [isHeld, count]);
}
