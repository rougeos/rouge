// Says to the window that a page has a dialog open, while it has: what is behind it is not searched
// (T3055).
import { createContext, useContext, useLayoutEffect } from "react";

export const SettingsDialogContext = createContext<((by: 1 | -1) => void) | undefined>(undefined);

export function useSettingsDialog(isOpen: boolean): void {
  const count = useContext(SettingsDialogContext);
  useLayoutEffect(() => {
    if (!isOpen || !count) {
      return undefined;
    }
    count(1);
    return () => count(-1);
  }, [isOpen, count]);
}
