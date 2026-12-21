// When the now-playing panel is out because the pointer is over it (T313; the owner, 2026-12-21:
// "I think the full expanded state could be on hover, and it would hide the part that's in the
// bar"). Three places count: the item in the bar (which stays where it is, faded, while the panel
// is out), the bar above the panel with the space between the bar and the panel, and the panel
// (the owner: "keep the area in the menu bar + the space between the menu bar and pill as active
// hover trigger in addition to the pill"). The panel goes back a moment after the pointer has left
// them all (the owner: "it takes too long to trigger when removing cursor").
//
// The item in the bar leaves at the start of the panel's way out and comes back at the end of its
// way back (the owner: "In the same way that they're at the leading edge of the entrance
// animation, they should be on the trailing edge of the exit"): `isItemAway` turns on with the
// panel and turns off only so long after it that the item's fade ends with the way back.
import { useEffect, useRef, useState } from "react";
import { LIQUID_MOTION } from "./liquid-motion.ts";

//
// Constants.
//

/** How long after the pointer leaves the panel goes back, in milliseconds. */
const LEAVE_MS = 90;

/** How long the item in the bar takes to come back or go, in seconds (its `duration-200`). */
export const NOW_PLAYING_ITEM_FADE_S = 0.2;

/** How long after the panel starts back the item starts coming back, in milliseconds. */
const RETURN_MS = (LIQUID_MOTION.backDuration - NOW_PLAYING_ITEM_FADE_S) * 1000;

//
// Hook.
//

export const useNowPlayingHover = () => {
  const [isOverItem, setOverItem] = useState(false);
  const [isOverGap, setOverGap] = useState(false);
  const [isOverPanel, setOverPanel] = useState(false);
  const [isHovered, setHovered] = useState(false);
  const [isItemAway, setItemAway] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);

  const isOver = isOverItem || isOverGap || isOverPanel;
  useEffect(() => {
    clearTimeout(timer.current);
    if (isOver) {
      setHovered(true);
      return undefined;
    }
    timer.current = setTimeout(() => setHovered(false), LEAVE_MS);
    return () => clearTimeout(timer.current);
  }, [isOver]);

  useEffect(() => {
    if (isHovered) {
      setItemAway(true);
      return undefined;
    }
    const t = setTimeout(() => setItemAway(false), RETURN_MS);
    return () => clearTimeout(t);
  }, [isHovered]);

  // A press brings it out as the pointer does (a keyboard, a touch); it goes back the same way.
  const onPress = () => setHovered(true);

  return { isHovered, isItemAway, onItemHover: setOverItem, onGapHover: setOverGap, onPanelHover: setOverPanel, onPress };
};

/** How far the item in the bar has gone, 0 in the bar to 1 gone, at a held moment of the panel's
 *  way out (`at` of 0.4 s) or back (`at` of 0.32 s): for a picture. */
export const nowPlayingItemAway = (hold: { readonly at: number; readonly isReturning: boolean }) => {
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  if (!hold.isReturning) return clamp((hold.at * LIQUID_MOTION.duration) / NOW_PLAYING_ITEM_FADE_S);
  const back = LIQUID_MOTION.backDuration;
  return 1 - clamp((hold.at * back - (back - NOW_PLAYING_ITEM_FADE_S)) / NOW_PLAYING_ITEM_FADE_S);
};
