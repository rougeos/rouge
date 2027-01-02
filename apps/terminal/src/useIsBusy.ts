// Whether a shell is shown as busy (T3159). A short command shows nothing, and what has come stays
// long enough to be seen as a mark and not as a flash.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";

/** How long something works before its mark comes. */
export const SHOWS_AFTER_MS = 1000;
/** How long a mark that has come stays at least. */
export const STAYS_MS = 1000;

export const useIsBusy = controller(function useIsBusy(isActive: boolean): boolean {
  const [shownAt, setShownAt] = useState<number>();
  const isShown = shownAt !== undefined;

  useEffect(() => {
    if (isActive === isShown) {
      return;
    }
    const wait = isActive ? SHOWS_AFTER_MS : Math.max(0, shownAt! + STAYS_MS - performance.now());
    const timer = setTimeout(() => setShownAt(isActive ? performance.now() : undefined), wait);
    return () => clearTimeout(timer);
  }, [isActive, isShown]);

  return isShown;
});
