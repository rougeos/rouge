// When the now-playing panel is out because the pointer is over it (T313; the owner, 2026-12-21:
// "I think the full expanded state could be on hover, and it would hide the part that's in the
// bar"). Three places count: the item in the bar, which brings the panel out; the band of the bar
// it was in, which keeps it out once it is (the item itself has left by then); and the panel. The
// panel goes back a moment after the pointer has left all of them, so that crossing the gap
// between the bar and the panel does not close it.
import { useEffect, useRef, useState } from "react";

//
// Constants.
//

/** How long after the pointer leaves the panel goes back, in milliseconds. */
const LEAVE_MS = 250;

//
// Hook.
//

export const useNowPlayingHover = () => {
  const [isOverItem, setOverItem] = useState(false);
  const [isOverBand, setOverBand] = useState(false);
  const [isOverPanel, setOverPanel] = useState(false);
  const [isHovered, setHovered] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);

  const isOver = (!isHovered && isOverItem) || isOverPanel || (isHovered && isOverBand);
  useEffect(() => {
    clearTimeout(timer.current);
    if (isOver) {
      setHovered(true);
      // The item leaves when the panel comes out, and may not say that the pointer left it.
      setOverItem(false);
      return undefined;
    }
    timer.current = setTimeout(() => setHovered(false), LEAVE_MS);
    return () => clearTimeout(timer.current);
  }, [isOver]);

  // A press brings it out as the pointer does (a keyboard, a touch); it goes back the same way.
  const onPress = () => setHovered(true);

  return { isHovered, onItemHover: setOverItem, onBandHover: setOverBand, onPanelHover: setOverPanel, onPress };
};
