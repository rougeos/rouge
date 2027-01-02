// What a sideways stroke means while the fingers are down, and at the lift
// (docs/proposals/back-swipe.md, "When it counts"). The values are the entry's sliders.
import { useEffect, useLayoutEffect, useRef, useState } from "react";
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

const NONE = { way: -1 as SwipeWay, travel: 0 };

//
// Hook.
//

/** Follows the strokes of an element's `onSwipe`, and tells how each one ended: `onEnd` comes in the
    same change that takes `travel` back to 0. `onArm` is called in the commit that first shows the
    swipe armed, and again only after the fingers have gone back under the line. */
export function useSwipe(values: SwipeValues, onEnd: (way: SwipeWay, hasCounted: boolean) => void, onArm: (() => void) | undefined): SwipeController {
  const [moved, setMoved] = useState(NONE);
  const [isArmed, setIsArmed] = useState(false);
  const [result, setResult] = useState<SwipeResult>();
  // The stroke under way: its way once it has moved, whether it has passed the line, whether
  // lifting would count, and whether `onArm` was called since it last passed the line.
  const stroke = useRef<{ way?: SwipeWay; isFar: boolean; isArmed: boolean; isTold: boolean } | undefined>(undefined);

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

  // Before the commit is sent, so that what `onArm` asks for travels with it.
  useLayoutEffect(() => {
    const s = stroke.current;
    if (isArmed && s && !s.isTold) {
      s.isTold = true;
      onArm?.();
    }
  }, [isArmed]);

  useEffect(() => addKeyListener(k => {
    if (k.key === "Escape" && stroke.current) {
      drop(false);
    }
  }), []);

  const onSwipe = (e: SwipeEvent) => {
    if (e.phase === "begin") {
      stroke.current = { isFar: false, isArmed: false, isTold: false };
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
    s.isTold &&= s.isFar;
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
