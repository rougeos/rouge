import { useLayoutEffect, useState } from "react";
import { controller } from "@rouge-kit/react";

// Put Back and Move to Trash share a key, and Put Back leaves Trash for the folder with the item
// selected: a second press on the way must not move it straight back. About a double press.
export const PLACE_SETTLE_MS = 500;

/** False for a moment after the window goes into Trash or out of it. */
export const useSettledPlace = controller(function useSettledPlace(isInTrash: boolean): boolean {
  const [place, setPlace] = useState({ isInTrash, isSettled: true });
  // While drawing, so that no press is heard between the new place and its effect.
  if (place.isInTrash !== isInTrash) {
    setPlace({ isInTrash, isSettled: false });
  }
  useLayoutEffect(() => {
    if (place.isSettled) {
      return;
    }
    const timer = setTimeout(() => setPlace(current => ({ ...current, isSettled: true })), PLACE_SETTLE_MS);
    return () => clearTimeout(timer);
  }, [place]);
  return place.isSettled && place.isInTrash === isInTrash;
});
