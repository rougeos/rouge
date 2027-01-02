// What a sideways stroke means while the fingers are down, and at the lift
// (docs/proposals/back-swipe.md, "When it counts"). The values are the entry's sliders.
import { useEffect, useRef, useState } from "react";
import { addKeyListener, instantly, type BackSwipeEvent } from "@rouge-kit/react";

//
// Types.
//

/** Which way a swipe goes in the history. */
export type SwipeWay = -1 | 1;

export interface SwipeValues {
  /** How far the fingers go for the lift to count, in points. */
  readonly distance: number;
  /** The same for a quick swipe. */
  readonly quickDistance: number;
  /** How fast a quick swipe is at the lift, in points a second. */
  readonly quickSpeed: number;
}

export interface Swipe {
  /** The way the fingers went, or last went. */
  readonly way: SwipeWay;
  /** How far they have gone that way; 0 with no swipe under way. */
  readonly travel: number;
  /** Lifting now would count. */
  readonly isArmed: boolean;
}

/** The last swipe, for the entry to say. */
export interface SwipeResult {
  readonly way: SwipeWay;
  readonly travel: number;
  readonly speed: number;
  readonly hasCounted: boolean;
}

export interface SwipeController {
  readonly swipe: Swipe;
  readonly result: SwipeResult | undefined;
  readonly onSwipe: (e: BackSwipeEvent) => void;
}

//
// Constants.
//

/** How far back under the line the fingers go to take it back. */
const TAKEN_BACK = 20;

/** How much farther sideways than up or down the whole stroke must have gone. */
const SIDEWAYS = 2;

const NONE = { way: -1 as SwipeWay, travel: 0 };

//
// Hook.
//

/** Follows the strokes of an element's `onBackSwipe`, and tells how each one ended: `onEnd` comes in the
    same change that takes `travel` back to 0. */
export function useSwipe(values: SwipeValues, onEnd: (way: SwipeWay, hasCounted: boolean) => void): SwipeController {
  const [moved, setMoved] = useState(NONE);
  const [isArmed, setIsArmed] = useState(false);
  const [result, setResult] = useState<SwipeResult>();
  // The stroke under way: its way once it has moved, whether it has passed the line, and
  // whether lifting would count.
  const stroke = useRef<{ way?: SwipeWay; isFar: boolean; isArmed: boolean } | undefined>(undefined);

  const ended = useRef(onEnd);
  useEffect(() => {
    ended.current = onEnd;
  });

  const drop = (hasCounted: boolean) => {
    const way = stroke.current?.way;
    stroke.current = undefined;
    setMoved(m => ({ ...m, travel: 0 }));
    setIsArmed(false);
    if (way) {
      ended.current(way, hasCounted);
    }
  };

  useEffect(() => addKeyListener(k => {
    if (k.key === "Escape" && stroke.current) {
      drop(false);
    }
  }), []);

  const onSwipe = (e: BackSwipeEvent) => {
    if (e.phase === "begin") {
      stroke.current = { isFar: false, isArmed: false };
      return;
    }
    const s = stroke.current;
    // Escape ended it, with the fingers still down.
    if (!s) {
      return;
    }
    s.way ??= e.x > 0 ? -1 : 1;
    const way = s.way;
    const travel = Math.max(0, -way * e.x);
    const isSideways = Math.abs(e.x) >= SIDEWAYS * Math.abs(e.y);
    s.isFar = travel >= values.distance - (s.isFar ? TAKEN_BACK : 0);
    if (e.phase === "move") {
      instantly(() => setMoved({ way, travel }));
      if (s.isArmed !== (s.isFar && isSideways)) {
        s.isArmed = !s.isArmed;
        // On its own, after the move: the move is drawn at once, and this with its motion.
        setTimeout(() => setIsArmed(stroke.current?.isArmed ?? false));
      }
      return;
    }
    if (e.phase === "cancel") {
      drop(false);
      return;
    }
    const speed = Math.max(0, -way * e.speed);
    const hasCounted = isSideways && (s.isFar || (travel >= values.quickDistance && speed >= values.quickSpeed));
    drop(hasCounted);
    setResult({ way, travel, speed, hasCounted });
  };

  return { swipe: { ...moved, isArmed }, result, onSwipe };
}
