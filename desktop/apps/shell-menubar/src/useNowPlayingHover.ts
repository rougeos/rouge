// When the now-playing panel is out because the pointer is over it (T555, step 3; the prototype's
// useNowPlayingHover, T313, T194; the owner, 2026-12-21: "I think the full expanded state could be
// on hover, and it would hide the part that's in the bar"). Three places count: the item in the bar
// (which stays where it is, faded, while the panel is out), the bar above the panel with the space
// between the bar and the panel, and the panel ("keep the area in the menu bar + the space between
// the menu bar and pill as active hover trigger in addition to the pill"). The panel goes back a
// moment after the pointer has left them all ("it takes too long to trigger when removing
// cursor"). A press brings it out as the pointer does, and the position's line held by the pointer
// keeps it out wherever the pointer goes. The panel blocked (a system change's pill holds the space
// under the bar): the pointer is still followed, but nothing grows or fades.
//
// A press that opened the player's app sends it back at once (T2913), wherever the pointer rests; it
// comes again once the pointer has left and come back, or at a press on the item.
//
// The component's own state (what the pointer does to it), not the app's: no controller.
import { useContext, useEffect, useRef, useState } from "react";
import { NOW_PLAYING_GROW, NOW_PLAYING_LEAVE_MS, NOW_PLAYING_START_MS, NowPlayingOpeningsContext } from "./nowPlaying.ts";

//
// Hook.
//

export const useNowPlayingHover = (isBlocked: boolean, isHeld: boolean) => {
  const [isOverItem, setOverItem] = useState(false);
  const [isOverGap, setOverGap] = useState(false);
  const [isOverPanel, setOverPanel] = useState(false);
  const [isHovered, setHovered] = useState(false);
  const [isItemShown, setItemShown] = useState(true);
  const [isGrown, setGrown] = useState(false);
  const [isMoving, setMoving] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const [isSentBack, setSentBack] = useState(false);
  const { count: openings } = useContext(NowPlayingOpeningsContext);
  const heard = useRef(openings);
  useEffect(() => {
    if (heard.current === openings) {
      return;
    }
    heard.current = openings;
    setSentBack(true);
    setHovered(false);
    // Their places go with the panel, and may not say that the pointer has left them.
    setOverGap(false);
    setOverPanel(false);
  }, [openings]);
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
    const t = setTimeout(() => setMoving(false), NOW_PLAYING_GROW.duration * 1.5);
    return () => clearTimeout(t);
  }, [isOut]);

  // What grows with the panel's shape starts when the shape does, a moment after it is drawn at
  // its start, so that it never leads the shape; it goes back at once.
  useEffect(() => {
    if (!isOut) {
      setGrown(false);
      return undefined;
    }
    const t = setTimeout(() => setGrown(true), NOW_PLAYING_START_MS);
    return () => clearTimeout(t);
  }, [isOut]);

  // The item fades out as soon as the panel starts out, and back in once the panel's content has
  // started to fade on the way back.
  useEffect(() => {
    if (isOut) {
      setItemShown(false);
      return undefined;
    }
    const t = setTimeout(() => setItemShown(true), NOW_PLAYING_GROW.inAtMs);
    return () => clearTimeout(t);
  }, [isOut]);

  const isOver = isOverItem || isOverGap || isOverPanel || isHeld;
  useEffect(() => {
    clearTimeout(timer.current);
    if (isSentBack) {
      // What passes under the pointer on the way back is not the pointer coming again.
      if (!isOver) {
        timer.current = setTimeout(() => setSentBack(false), NOW_PLAYING_GROW.duration * 1.5);
      }
      return () => clearTimeout(timer.current);
    }
    if (isOver) {
      setHovered(true);
      return undefined;
    }
    timer.current = setTimeout(() => setHovered(false), NOW_PLAYING_LEAVE_MS);
    return () => clearTimeout(timer.current);
  }, [isOver, isSentBack]);

  return {
    isHovered,
    isOut,
    isGrown,
    isMoving,
    isItemShown,
    onItemHover: setOverItem,
    onGapHover: setOverGap,
    onPanelHover: setOverPanel,
    // What played has gone: the pointer's places and what a press asked for go with it.
    onGone: () => {
      setOverItem(false);
      setOverGap(false);
      setOverPanel(false);
      setHovered(false);
    },
    onPress: () => {
      setSentBack(false);
      setHovered(true);
    },
  };
};
