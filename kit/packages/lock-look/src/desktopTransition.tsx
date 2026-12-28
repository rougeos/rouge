// The way from a screen over the desktop into the desktop, and back (T232, T310): the desktop comes
// from a little smaller, blurred, as the screen leaves, on one curve. Over the person's own wallpaper
// that wallpaper stays where it is, and only what is over it moves. `children` draws the screen that
// leaves: a LeavingScreen with the same `testID`, whose `<testID>-leave` the desktop's blur follows.
import { useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Frost, isZoomable, percent } from "./frost.ts";
import type { LockLeaving } from "./leavingScreen.tsx";

//
// Types.
//

/** What of the desktop moves by itself, over the person's own wallpaper. */
interface DesktopMotion {
  readonly isBarHidden: boolean;
  readonly windowsScale: number;
  readonly barMotion: { readonly d: number; readonly e: NonNullable<LockLeaving["curve"]> } | undefined;
}

//
// Constants.
//

/** Signing in, as the owner settled it (T310: "The start should be SMOOTH and the end as well. Like a
 *  very soft landing."). `from` is the size the desktop comes from. */
export const SIGN_IN = {
  length: 1, curve: [0.5, 0, 0.1, 1], from: 0.94, zoom: 1.1, blur: 8, travel: 1.6, streak: 0,
} as const;

/** Locking, as the owner settled it (T310): the same way back, with a longer landing, and the flakes glide
 *  on after the rest is in place. */
export const LOCKING = {
  ...SIGN_IN, length: 1.2, curve: [0.2, 0, 0, 1], sceneLength: 3, lensFade: 1.2, isArriving: true,
} as const;

//
// Props.
//

interface DesktopTransitionProps {
  readonly w: number;
  readonly h: number;
  readonly testID: string;
  /** Set as the screen leaves, and kept while the desktop is there. */
  readonly isLeaving: boolean;
  /** Reduced motion: the fade alone. */
  readonly isReduced?: boolean;
  /** The move held at this point of it, 0 to 1 (previews). */
  readonly at?: number;
  /** With `isArriving`, the screen comes back over the desktop (locking). */
  readonly move?: Omit<LockLeaving, "at" | "isReduced">;
  /** The size the desktop comes from. */
  readonly from?: number;
  /** What is behind the screen is the person's own wallpaper, sharp or blurred. */
  readonly wallpaper?: "own" | "ownBlurred";
  readonly desktop: ReactNode | ((motion: DesktopMotion) => ReactNode);
  /** The desktop is there and the screen has gone. */
  readonly onFinish?: () => void;
  /** The screen, given its move and what to call once it has come (LeavingScreen's `leaving` and
   *  `onArrive`). */
  readonly children: (leaving: LockLeaving | undefined, onArrive: () => void) => ReactNode;
}

//
// Style.
//

const Stage = tiwi.view`
  relative
  overflow-hidden
  bg-black
`;

const Behind = tiwi.view`
  absolute
`;

//
// Component.
//

export const DesktopTransition: FC<DesktopTransitionProps> = props => {
  const { w, h, testID, isLeaving, isReduced, at, move = SIGN_IN, from = SIGN_IN.from, wallpaper, desktop, onFinish, children } = props;
  const { length, curve } = move;
  const isLocking = !!props.move?.isArriving;
  const [hasArrived, setHasArrived] = useState(false);
  const [hasFinished, setHasFinished] = useState(false);
  const finish = useRef(onFinish);
  finish.current = onFinish;
  // The desktop is mounted at the size it comes from, and set to its own on the next commit.
  useEffect(() => {
    if (!isLeaving) {
      setHasArrived(false);
      setHasFinished(false);
      return;
    }
    if (at !== undefined || hasFinished) {
      return;
    }
    setHasArrived(true);
    const timer = setTimeout(() => {
      setHasFinished(true);
      finish.current?.();
    }, length * 1000 + 150);
    return () => clearTimeout(timer);
  }, [isLeaving, at, length, hasFinished]);

  // Locking, the desktop is removed once the screen's own move is done, though the flakes glide on:
  // while it is there it keeps the keyboard focus, so the password field could not take it (T310:
  // "It should be as soon as the UI animation is done, not the full animation."). Drawn as one, it
  // leaves once its frost is off and the field is there (`onArrive`).
  const [isCovered, setIsCovered] = useState(false);
  const [isDesktopLeft, setIsDesktopLeft] = useState(false);
  useEffect(() => {
    if (!isLocking) {
      setIsCovered(false);
      setIsDesktopLeft(false);
      return;
    }
    const timer = setTimeout(() => setIsCovered(true), length * 1000 + 100);
    return () => clearTimeout(timer);
  }, [isLocking, length]);

  const initial = isReduced ? 1 : from;
  const zoomed = at !== undefined ? initial + (1 - initial) * at : isLeaving && hasArrived ? 1 : initial;
  // The person's own wallpaper, blurred behind the screen, comes into focus as the desktop.
  const blur = wallpaper === "own" ? 0 : wallpaper === "ownBlurred" ? 40 : isReduced ? 0 : move.blur ?? 0;
  // Otherwise the whole desktop, its bar with it, comes and leaves as one drawing, on the renderer's
  // own zoom, when that can play the move.
  const isDrawnOnce = !wallpaper && !!curve && at === undefined && initial !== 1 && isZoomable(initial, blur);
  const place = { abs: [0, 0] as [number, number], w, h };
  const motion = curve ? { motion: { d: length, e: [...curve] } } : {};
  const leaving = isLeaving || isLocking ? { ...move, at: isLocking ? undefined : at, isReduced } : undefined;
  const isIn = isLeaving && hasFinished;
  const hasDesktop = isLeaving || (isLocking && !isCovered && !(isDrawnOnce && isDesktopLeft));

  return (
    <Stage style={{ w, h }}>
      {hasDesktop ? (
        <Frost.Provider value={!isDrawnOnce || isIn}>
          <Behind
            role="none"
            spring={curve ? undefined : [length, 0]}
            style={isDrawnOnce ? { ...place, enter: `zoom-${percent(initial)}`, exit: `scale-${percent(initial)}`, blur_fade: blur, ...motion } : { ...place, scale: wallpaper ? 1 : zoomed, ...motion }}
            bind={blur > 0 && !isDrawnOnce ? [{ p: "blur", src: `${testID}-leave`, i: [0, 1], o: [blur, 0] }] : undefined}
          >
            {typeof desktop === "function" ? desktop({
              isBarHidden: !!wallpaper && at === undefined && !(isLeaving && hasArrived) && !isReduced,
              windowsScale: wallpaper ? zoomed : 1,
              barMotion: curve ? { d: length, e: curve } : undefined,
            }) : desktop}
          </Behind>
        </Frost.Provider>
      ) : null}
      {isIn ? null : children(leaving, () => setIsDesktopLeft(true))}
    </Stage>
  );
};
