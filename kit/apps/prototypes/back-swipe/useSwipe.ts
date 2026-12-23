// What a sideways stroke means while the fingers are down, and at the lift
// (docs/proposals/back-swipe.md, "When it counts"). The values are the entry's sliders.
import { useEffect, useRef, useState } from "react";
import { addKeyListener, instantly, type SwipeEvent } from "@rouge-kit/react";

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
  readonly onSwipe: (e: SwipeEvent) => void;
}

//
// Constants.
//

/** How far back under the line the fingers go to take it back. */
const TAKEN_BACK = 20;

/** How much farther sideways than up or down the whole stroke must have gone. */
const SIDEWAYS = 2;

const NONE: Swipe = { way: -1, travel: 0, isArmed: false };

//
// Hook.
//

/** Follows the strokes of an element's `onSwipe`, and calls `onGo` for one that counts. */
export function useSwipe(values: SwipeValues, onGo: (way: SwipeWay) => void): SwipeController {
  const [swipe, setSwipe] = useState(NONE);
  const [result, setResult] = useState<SwipeResult>();
  // The stroke under way: its way once it has moved, and whether it has passed the line.
  const stroke = useRef<{ way?: SwipeWay; isFar: boolean } | undefined>(undefined);

  const drop = () => {
    stroke.current = undefined;
    setSwipe(s => ({ ...s, travel: 0, isArmed: false }));
  };

  useEffect(() => addKeyListener(k => {
    if (k.key === "Escape" && stroke.current) {
      drop();
    }
  }), []);

  const onSwipe = (e: SwipeEvent) => {
    if (e.phase === "begin") {
      stroke.current = { isFar: false };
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
      instantly(() => setSwipe({ way, travel, isArmed: s.isFar && isSideways }));
      return;
    }
    drop();
    if (e.phase === "cancel") {
      return;
    }
    const speed = Math.max(0, -way * e.speed);
    const hasCounted = isSideways && (s.isFar || (travel >= values.quickDistance && speed >= values.quickSpeed));
    setResult({ way, travel, speed, hasCounted });
    if (hasCounted) {
      onGo(way);
    }
  };

  return { swipe, result, onSwipe };
}
