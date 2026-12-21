// The now-playing panel, grown out of the item in the black bar (T313; the owner, 2026-12-21:
// "let's give the impression that it's the element in the menu bar that zooms and grows and
// becomes the pill. With its content blurcrossfading to the new content. More like the Apple
// dynamic island."). A black shape with continuous corners starts as the item's own box, inside
// the bar (black on black, so it is not seen), and grows on a spring to the panel's place 8 pt
// under the bar; the panel (NowPlayingPanel) is in it, clipped by it, growing from the item's size
// with a blur cross-fade while the item grows toward it and fades out (the item is its caller's).
// Let go, it shrinks back into the item the same way. A picture can hold a moment of either way.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { NOW_PLAYING_PANEL, NowPlayingPanel } from "./nowPlayingPanel.tsx";
import type { NowPlayingTrack } from "./nowPlaying.ts";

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

/** Where the shape is: just added at the item's box, grown (or growing), shrinking, or gone. */
type Stage = "start" | "out" | "back" | "gone";

//
// Constants.
//

/** The bar's height, and the space between it and the panel. */
const BAR = 28;
const GAP = 8;

/** The spring the shape, its content and the item move on: duration in seconds, and bounce (a
 *  little, as the island's). */
export const NOW_PLAYING_GROW: [number, number] = [0.5, 0.12];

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
  /** Shown: it grows out (or stays); not shown: it shrinks back into the item. */
  readonly isShown: boolean;
  /** A moment held still, for a picture: a share of the way out or of the way back. */
  readonly hold: { readonly at: number; readonly isReturning: boolean } | undefined;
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
  absolute
  flex
  items-center
  justify-center
  overflow-hidden
  bg-black
  rounded-[22px]
  corner-continuous
`;

const Content = tiwi.view`
  shrink-0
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

/** How far a held moment is grown, 0 the item to 1 the panel: the spring's way, eased out. */
export const nowPlayingGrown = (hold: { readonly at: number; readonly isReturning: boolean }) => {
  const e = 1 - Math.pow(1 - Math.min(1, Math.max(0, hold.at)), 3);
  return hold.isReturning ? 1 - e : e;
};

export const NowPlayingExpanded: FC<NowPlayingExpandedProps> = props => {
  const { track, isPlaying, elapsed, from, isShown, hold, screenWidth, testID, onHoverChange, onPrevious, onPlayPause, onNext } = props;
  const [stage, setStage] = useState<Stage>(isShown ? "out" : "gone");
  const isHeld = hold !== undefined;
  const stageRef = useRef(stage);
  stageRef.current = stage;

  useEffect(() => {
    if (isHeld) return undefined;
    if (isShown) {
      if (stageRef.current !== "gone") {
        setStage("out");
        return undefined;
      }
      // Drawn once at the item's box, then grown, so that it grows from there.
      setStage("start");
      const t = setTimeout(() => setStage("out"), 30);
      return () => clearTimeout(t);
    }
    if (stageRef.current === "gone") return undefined;
    setStage("back");
    const t = setTimeout(() => setStage("gone"), NOW_PLAYING_GROW[0] * 1000);
    return () => clearTimeout(t);
  }, [isShown, isHeld]);

  if (!isHeld && stage === "gone") return null;
  const to = nowPlayingPanelBox(screenWidth);
  const p = isHeld ? nowPlayingGrown(hold) : stage === "out" ? 1 : 0;
  const mix = (a: number, b: number) => a + (b - a) * p;
  const box = { x: mix(from.x, to.x), y: mix(from.y, to.y), w: mix(from.w, to.w), h: mix(from.h, to.h) };
  // The content grows from the item's width to its own, fading in with a blur as the item fades
  // out: the two cross.
  const scale = mix(from.w / to.w, 1);

  return (
    <Shape
      role="none"
      testID={`${testID}-shape`}
      spring={isHeld ? undefined : NOW_PLAYING_GROW}
      style={{ abs: [box.x, box.y], w: box.w, h: box.h }}
      onHoverChange={onHoverChange}
    >
      <Content
        role="none"
        spring={isHeld ? undefined : NOW_PLAYING_GROW}
        style={{ w: to.w, h: to.h, scale, opacity: p, blur: BLUR * (1 - p) }}
      >
        <NowPlayingPanel track={track} isPlaying={isPlaying} elapsed={elapsed} testID={`${testID}-panel`} onPrevious={onPrevious} onPlayPause={onPlayPause} onNext={onNext} />
      </Content>
    </Shape>
  );
};
