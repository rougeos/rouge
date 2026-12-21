// The now-playing panel, grown out of the item in the black bar (T313; the owner, 2026-12-21:
// "let's give the impression that it's the element in the menu bar that zooms and grows and
// becomes the pill [...] More like the Apple dynamic island."). A black shape with continuous
// corners starts as the item's own box, inside the bar (black on black, so it is not seen), and
// grows to the panel's place 8 pt under the bar on the grow's curve (NowPlayingMover); the panel
// (NowPlayingPanel) is in it, clipped by it, growing from the item's size. The item (its caller's)
// grows toward it and fades out with a blur first; the panel's content fades in with a blur when
// the grow says: half over the item's fade in the bar (the owner: "a little more of a crossfade,
// but with not full cross timing. Maybe like 50% overlap"), from halfway around the notch (a fade
// to black). Let go, it shrinks back into the item the other way round. A picture can hold a
// moment of either way.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { NowPlayingFade } from "./nowPlayingFade.tsx";
import { NowPlayingMover } from "./nowPlayingMover.tsx";
import { NOW_PLAYING_PANEL, NowPlayingPanel } from "./nowPlayingPanel.tsx";
import type { NowPlayingGrow, NowPlayingTrack } from "./nowPlaying.ts";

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

/** Where the shape is: just added at the item's box, grown (or growing), shrinking, or gone. */
type Stage = "start" | "out" | "back" | "gone";

//
// Constants.
//

/** The bar's height, and the space between it and the panel. */
const BAR = 28;
const GAP = 8;

/** How much the content blurs while it is faded out, in points. */
const BLUR = 6;

/** How long the shape is drawn at its start before it grows, in milliseconds, so that it grows
 *  from there; what grows with it waits as long (useNowPlayingHover). */
export const NOW_PLAYING_START_MS = 30;

/** How much wider the shape starts than the item, on each side: a pill around the item, the
 *  bar's height (the owner: "The pill initial size should be as if it was around our menu bar
 *  content"). */
export const NOW_PLAYING_START_PAD = 6;

//
// Props.
//

interface NowPlayingExpandedProps {
  readonly track: NowPlayingTrack;
  readonly isPlaying: boolean;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  /** The item's box in the bar, where the shape grows from and shrinks back to. */
  readonly from: NowPlayingBox;
  /** How it grows: its time and its curve. */
  readonly grow: NowPlayingGrow;
  /** Shown: it grows out (or stays); not shown: it shrinks back into the item. */
  readonly isShown: boolean;
  readonly hold: NowPlayingHold | undefined;
  readonly screenWidth: number;
  readonly testID: string;
  readonly onHoverChange: (isOver: boolean) => void;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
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
  rounded-[22px]
  corner-continuous
`;

//
// Component.
//

/** Where the panel rests, on a screen of this width. */
export const nowPlayingPanelBox = (screenWidth: number): NowPlayingBox => ({
  x: (screenWidth - NOW_PLAYING_PANEL.w) / 2,
  y: BAR + GAP,
  w: NOW_PLAYING_PANEL.w,
  h: NOW_PLAYING_PANEL.h,
});

/** How far a held moment (a share of the grow's time) is grown, 0 the item to 1 the panel: on
 *  a spring of that time and bounce (stiffness (2π/time)², damping 4π(1 − bounce)/time, a mass
 *  of 1; the reference app's curve is drawn as such a spring with no bounce), or eased in and out. */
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

/** How much of the item and of the panel's content shows at a held moment of the grow: the one
 *  leaving fades from the start, the other from when that way's fades say. */
export const nowPlayingFades = (hold: NowPlayingHold, grow: NowPlayingGrow) => {
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  const ms = hold.at * grow.duration;
  const fades = hold.isReturning ? grow.closing : grow.opening;
  const leaving = 1 - clamp(ms / fades.out);
  const coming = clamp((ms - fades.inAt) / fades.in);
  return hold.isReturning ? { item: coming, content: leaving } : { item: leaving, content: coming };
};

export const NowPlayingExpanded: FC<NowPlayingExpandedProps> = props => {
  const { track, isPlaying, elapsed, from, grow, isShown, hold, screenWidth, testID, onHoverChange, onPrevious, onPlayPause, onNext } = props;
  const [stage, setStage] = useState<Stage>(isShown ? "out" : "gone");
  const [isContentShown, setContentShown] = useState(isShown);
  const isHeld = hold !== undefined;
  const stageRef = useRef(stage);
  stageRef.current = stage;

  useEffect(() => {
    if (isHeld) return undefined;
    if (isShown) {
      // The content comes in when the grow says, after the item has started to fade.
      const content = setTimeout(() => setContentShown(true), grow.opening.inAt);
      if (stageRef.current !== "gone") {
        setStage("out");
        return () => clearTimeout(content);
      }
      // Drawn once at the item's box, then grown, so that it grows from there.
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
  const to = nowPlayingPanelBox(screenWidth);
  const p = isHeld ? nowPlayingGrown(hold, grow) : stage === "out" ? 1 : 0;
  const shown = isHeld ? nowPlayingFades(hold, grow).content : isContentShown ? 1 : 0;
  const mix = (a: number, b: number) => a + (b - a) * p;
  // The content grows from the item's width to its own.
  const scale = mix(from.w / to.w, 1);

  return (
    <NowPlayingMover grow={grow} isMoving style={{ abs: [mix(from.x, to.x), mix(from.y, to.y)], w: mix(from.w, to.w), h: mix(from.h, to.h) }}>
      <Shape role="none" testID={`${testID}-shape`} onHoverChange={onHoverChange}>
        <NowPlayingMover grow={grow} isMoving style={{ w: to.w, h: to.h, scale }}>
          <NowPlayingFade isMoving shown={shown} time={isContentShown ? grow.opening.in : grow.closing.out} blur={grow.hasBlur ? BLUR : 0}>
            <NowPlayingPanel track={track} isPlaying={isPlaying} elapsed={elapsed} testID={`${testID}-panel`} onPrevious={onPrevious} onPlayPause={onPlayPause} onNext={onNext} />
          </NowPlayingFade>
        </NowPlayingMover>
      </Shape>
    </NowPlayingMover>
  );
};
