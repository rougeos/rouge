// The now-playing motion (T313), for whatever grows out of the black bar with it: the now-playing
// panel (NowPlayingExpanded) and the system change overlay grown with it (BarOverlay, T344, T194). A
// black shape with continuous corners starts at a box inside the bar (black on black, so it is not
// seen), is drawn there a moment, and grows to its place under the bar on the grow's curve
// (NowPlayingMover); what it holds is in it, clipped by it, growing from the start's width to its
// own (the panel) or kept at its size and moving from the start's middle to its place (the
// overlay, from its icon), and fades in with a blur when the grow says. Let go, it shrinks back
// the other way round, its content fading first. A picture can hold a moment of either way. While
// the shape is a pill, its ends are the bar's longer, smoother ones (corner-smoothing-bar-pill,
// T347; the owner, 2026-12-22: "Let's go with 0.25 for the bigger black pills.").
import { useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { NowPlayingFade } from "./nowPlayingFade.tsx";
import { NowPlayingMover } from "./nowPlayingMover.tsx";
import type { NowPlayingGrow } from "./nowPlaying.ts";

//
// Types.
//

/** A box, in the caller's points. */
export interface NowPlayingBox {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

/** A moment held still, for a picture: a share of the way out or of the way back. */
export interface NowPlayingHold {
  readonly at: number;
  readonly isReturning: boolean;
}

/** Where the shape is: just added at its start, grown (or growing), shrinking, or gone. */
type Stage = "start" | "out" | "back" | "gone";

//
// Constants.
//

/** How much the content blurs while it is faded out, in points. */
const BLUR = 6;

/** How long the shape is drawn at its start before it grows, in milliseconds, so that it grows
 *  from there; what grows with it waits as long (useNowPlayingHover). */
export const NOW_PLAYING_START_MS = 30;

//
// Props.
//

interface NowPlayingGrowthProps {
  /** Where the shape grows from and shrinks back to, inside the bar. */
  readonly from: NowPlayingBox;
  /** Where it rests, and the size its content is laid out at. */
  readonly to: NowPlayingBox;
  /** How it grows: its time and its curve. */
  readonly grow: NowPlayingGrow;
  /** Its corners: the panel's 22 pt, or fully rounded (a pill). */
  readonly corners: "panel" | "pill";
  /** How the content grows with it: undefined, scaled from the start's width (the panel, from the
   *  item); a number, kept at its own size, this far across it at the start's middle (the
   *  overlay, from its icon), moving to its place as the shape grows. */
  readonly startAnchor: number | undefined;
  /** Shown: it grows out (or stays); not shown: it shrinks back. */
  readonly isShown: boolean;
  readonly hold: NowPlayingHold | undefined;
  readonly testID: string;
  /** The pointer coming over the shape or leaving it; undefined where that changes nothing. */
  readonly onHoverChange: ((isOver: boolean) => void) | undefined;
  readonly children: ReactNode;
}

//
// Style.
//

const Shape = tiwi.view`
  flex
  items-center
  justify-center
  w-full
  h-full
  overflow-hidden
  bg-black
  corner-continuous
  corner-smoothing-bar-pill

  ${{
    corners: {
      panel: `rounded-[22px]`,
      pill: `rounded-full`,
    },
  }}
`;

//
// Component.
//

/** How far a held moment (a share of the grow's time) is grown, 0 the start to 1 the rest: on a
 *  spring of that time and bounce (stiffness (2π/time)², damping 4π(1 − bounce)/time, a mass of
 *  1; the reference app's curve is drawn as such a spring with no bounce), or eased in and out. */
export const nowPlayingGrown = (hold: NowPlayingHold, grow: NowPlayingGrow) => {
  const t = Math.min(1, Math.max(0, hold.at));
  let e: number;
  if (grow.curve === "spring" || grow.curve === "reference") {
    const w = (2 * Math.PI) / (grow.duration / 1000);
    const s = t * (grow.duration / 1000);
    const z = 1 - grow.bounce;
    if (z >= 1) e = 1 - Math.exp(-w * s) * (1 + w * s);
    else {
      const wd = w * Math.sqrt(1 - z * z);
      e = 1 - Math.exp(-z * w * s) * (Math.cos(wd * s) + ((z * w) / wd) * Math.sin(wd * s));
    }
  } else e = t < 0.5 ? 4 * t * t * t : 1 - Math.pow(2 - 2 * t, 3) / 2;
  return hold.isReturning ? 1 - e : e;
};

/** How much of what is in the bar (the item) and of the shape's content shows at a held moment of
 *  the grow: the one leaving fades from the start, the other from when that way's fades say. */
export const nowPlayingFades = (hold: NowPlayingHold, grow: NowPlayingGrow) => {
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  const ms = hold.at * grow.duration;
  const fades = hold.isReturning ? grow.closing : grow.opening;
  const leaving = 1 - clamp(ms / fades.out);
  const coming = clamp((ms - fades.inAt) / fades.in);
  return hold.isReturning ? { item: coming, content: leaving } : { item: leaving, content: coming };
};

export const NowPlayingGrowth: FC<NowPlayingGrowthProps> = props => {
  const { from, to, grow, corners, startAnchor, isShown, hold, testID, onHoverChange, children } = props;
  const [stage, setStage] = useState<Stage>(isShown ? "out" : "gone");
  const [isContentShown, setContentShown] = useState(isShown);
  const isHeld = hold !== undefined;
  const stageRef = useRef(stage);
  stageRef.current = stage;

  useEffect(() => {
    if (isHeld) return undefined;
    if (isShown) {
      // The content comes in when the grow says, after what is in the bar has started to fade.
      const content = setTimeout(() => setContentShown(true), grow.opening.inAt);
      if (stageRef.current !== "gone") {
        setStage("out");
        return () => clearTimeout(content);
      }
      // Drawn once at its start, then grown, so that it grows from there.
      setStage("start");
      const t = setTimeout(() => setStage("out"), NOW_PLAYING_START_MS);
      return () => {
        clearTimeout(t);
        clearTimeout(content);
      };
    }
    setContentShown(false);
    if (stageRef.current === "gone") return undefined;
    setStage("back");
    // A spring settles a little after its time; the shape is black on the bar's black by then.
    const t = setTimeout(() => setStage("gone"), grow.duration * 1.5);
    return () => clearTimeout(t);
  }, [isShown, isHeld, grow.duration, grow.opening.inAt]);

  if (!isHeld && stage === "gone") return null;
  const p = isHeld ? nowPlayingGrown(hold, grow) : stage === "out" ? 1 : 0;
  const shown = isHeld ? nowPlayingFades(hold, grow).content : isContentShown ? 1 : 0;
  const mix = (a: number, b: number) => a + (b - a) * p;
  // The content grows from the start's width to its own, or keeps its size and moves from its
  // anchor at the start's middle to its place.
  const inner =
    startAnchor === undefined
      ? { w: to.w, h: to.h, scale: mix(from.w / to.w, 1) }
      : { w: to.w, h: to.h, off: [(to.w / 2 - startAnchor) * (1 - p), 0] };

  return (
    <NowPlayingMover grow={grow} isMoving style={{ abs: [mix(from.x, to.x), mix(from.y, to.y)], w: mix(from.w, to.w), h: mix(from.h, to.h) }}>
      <Shape role="none" $corners={corners} testID={testID} onHoverChange={onHoverChange}>
        <NowPlayingMover grow={grow} isMoving style={inner}>
          <NowPlayingFade isMoving shown={shown} time={isContentShown ? grow.opening.in : grow.closing.out} blur={grow.hasBlur ? BLUR : 0}>
            {children}
          </NowPlayingFade>
        </NowPlayingMover>
      </Shape>
    </NowPlayingMover>
  );
};
