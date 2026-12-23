// When the now-playing panel is out because the pointer is over it (T313; the owner, 2026-12-21:
// "I think the full expanded state could be on hover, and it would hide the part that's in the
// bar"). Three places count: the item in the bar (which stays where it is, faded, while the panel
// is out), the bar above the panel with the space between the bar and the panel, and the panel
// (the owner: "keep the area in the menu bar + the space between the menu bar and pill as active
// hover trigger in addition to the pill"). The panel goes back a moment after the pointer has left
// them all (the owner: "it takes too long to trigger when removing cursor").
//
// In the bar's middle as one system (T194), two more inputs: the panel blocked while a system
// change's overlay holds the space under the bar (the pointer is still followed, but nothing grows
// or fades), and the panel held out by the entry's switch as if the pointer stayed over it.
import { useEffect, useRef, useState } from "react";
import { NOW_PLAYING_START_MS } from "./nowPlayingGrowth.tsx";
import type { NowPlayingGrow } from "./nowPlaying.ts";

//
// Constants.
//

/** How long after the pointer leaves the panel goes back, in milliseconds. */
const LEAVE_MS = 90;

//
// Hook.
//

export const useNowPlayingHover = (grow: NowPlayingGrow, isBlocked: boolean, isHeld: boolean) => {
  const [isOverItem, setOverItem] = useState(false);
  const [isOverGap, setOverGap] = useState(false);
  const [isOverPanel, setOverPanel] = useState(false);
  const [isHovered, setHovered] = useState(false);
  const [isItemShown, setItemShown] = useState(true);
  const [isGrown, setGrown] = useState(false);
  const [isMoving, setMoving] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  // Out of the bar, into the panel: wanted, and not blocked.
  const isOut = isHovered && !isBlocked;

  // Moving from the pointer's arrival until the way back has settled: only then do the item's
  // place and fade move on curves, so that a change of the item's size at rest (a new title) lands
  // at once instead of sliding.
  useEffect(() => {
    if (isOut) {
      setMoving(true);
      return undefined;
    }
    const t = setTimeout(() => setMoving(false), grow.duration * 1.5);
    return () => clearTimeout(t);
  }, [isOut, grow.duration]);

  // What grows with the panel's shape starts when the shape does, a moment after it is drawn at
  // its start (NOW_PLAYING_START_MS), so that it never leads the shape; it goes back at once.
  useEffect(() => {
    if (!isOut) {
      setGrown(false);
      return undefined;
    }
    const t = setTimeout(() => setGrown(true), NOW_PLAYING_START_MS);
    return () => clearTimeout(t);
  }, [isOut]);

  // The item fades out as soon as the panel starts out, and back in when the grow says, after the
  // panel's content has started to fade on the way back.
  useEffect(() => {
    if (isOut) {
      setItemShown(false);
      return undefined;
    }
    const t = setTimeout(() => setItemShown(true), grow.closing.inAt);
    return () => clearTimeout(t);
  }, [isOut, grow.closing.inAt]);

  const isOver = isOverItem || isOverGap || isOverPanel || isHeld;
  useEffect(() => {
    clearTimeout(timer.current);
    if (isOver) {
      setHovered(true);
      return undefined;
    }
    timer.current = setTimeout(() => setHovered(false), LEAVE_MS);
    return () => clearTimeout(timer.current);
  }, [isOver]);

  // A press brings it out as the pointer does (a keyboard, a touch); it goes back the same way.
  const onPress = () => setHovered(true);

  return { isHovered, isGrown, isMoving, isItemShown, onItemHover: setOverItem, onGapHover: setOverGap, onPanelHover: setOverPanel, onPress };
};
