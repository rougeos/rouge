// The now-playing panel, grown out of the item in the black bar (T313; the owner, 2026-12-21:
// "let's give the impression that it's the element in the menu bar that zooms and grows and
// becomes the pill [...] More like the Apple dynamic island."). A black shape with continuous
// corners starts as the item's own box, inside the bar (black on black, so it is not seen), and
// grows to the panel's place 8 pt under the bar, eased in and out (NowPlayingMover); the panel
// (NowPlayingPanel) is in it, clipped by it, growing from the item's size. The item (its caller's)
// grows toward it and fades out with a blur first; the panel's content fades in with a blur only
// from halfway, so between the two there is only black (the owner: "it should be a fade to black
// instead of a cross fade"). Let go, it shrinks back into the item the other way round. A picture
// can hold a moment of either way.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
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

/** How long the item and the panel's content each take to fade, in seconds (their
 *  `duration-100`): the one leaving fades from the start, the other from halfway. */
const FADE_S = 0.1;

/** How much the content blurs while it is faded out, in points. */
const BLUR = 6;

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

const Fade = tiwi.view`
  transition
  duration-100
  ease-out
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

/** How far a held moment is grown, 0 the item to 1 the panel: eased in and out. */
export const nowPlayingGrown = (hold: NowPlayingHold) => {
  const t = Math.min(1, Math.max(0, hold.at));
  const e = t < 0.5 ? 4 * t * t * t : 1 - Math.pow(2 - 2 * t, 3) / 2;
  return hold.isReturning ? 1 - e : e;
};

/** How much of the item and of the panel's content shows at a held moment of a grow this long:
 *  the one leaving fades first, the other only from halfway. */
export const nowPlayingFades = (hold: NowPlayingHold, grow: NowPlayingGrow) => {
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  const d = grow.duration / 1000;
  const s = hold.at * d;
  const first = 1 - clamp(s / FADE_S);
  const second = clamp((s - d / 2) / FADE_S);
  return hold.isReturning ? { item: second, content: first } : { item: first, content: second };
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
      // The content comes in from halfway, once the item has faded out.
      const content = setTimeout(() => setContentShown(true), grow.duration / 2);
      if (stageRef.current !== "gone") {
        setStage("out");
        return () => clearTimeout(content);
      }
      // Drawn once at the item's box, then grown, so that it grows from there.
      setStage("start");
      const t = setTimeout(() => setStage("out"), 30);
      return () => {
        clearTimeout(t);
        clearTimeout(content);
      };
    }
    setContentShown(false);
    if (stageRef.current === "gone") return undefined;
    setStage("back");
    const t = setTimeout(() => setStage("gone"), grow.duration);
    return () => clearTimeout(t);
  }, [isShown, isHeld, grow.duration]);

  if (!isHeld && stage === "gone") return null;
  const to = nowPlayingPanelBox(screenWidth);
  const p = isHeld ? nowPlayingGrown(hold) : stage === "out" ? 1 : 0;
  const shown = isHeld ? nowPlayingFades(hold, grow).content : isContentShown ? 1 : 0;
  const mix = (a: number, b: number) => a + (b - a) * p;
  // The content grows from the item's width to its own.
  const scale = mix(from.w / to.w, 1);

  return (
    <NowPlayingMover grow={grow} style={{ abs: [mix(from.x, to.x), mix(from.y, to.y)], w: mix(from.w, to.w), h: mix(from.h, to.h) }}>
      <Shape role="none" testID={`${testID}-shape`} onHoverChange={onHoverChange}>
        <NowPlayingMover grow={grow} style={{ w: to.w, h: to.h, scale }}>
          <Fade role="none" style={{ opacity: shown, blur: BLUR * (1 - shown) }}>
            <NowPlayingPanel track={track} isPlaying={isPlaying} elapsed={elapsed} testID={`${testID}-panel`} onPrevious={onPrevious} onPlayPause={onPlayPause} onNext={onNext} />
          </Fade>
        </NowPlayingMover>
      </Shape>
    </NowPlayingMover>
  );
};
