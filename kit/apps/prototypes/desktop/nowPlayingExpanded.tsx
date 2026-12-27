// The now-playing panel, grown out of the item in the black bar (T313; the owner, 2026-12-21:
// "let's give the impression that it's the element in the menu bar that zooms and grows and
// becomes the pill [...] More like the Apple dynamic island."). The now-playing motion
// (NowPlayingGrowth): a black shape with continuous corners starts as a pill around the item,
// inside the bar, and grows to the panel's place 8 pt under the bar; the panel (NowPlayingPanel) is
// in it, clipped by it, growing from the item's size. The item (its caller's) grows toward it and
// fades out with a blur first; the panel's content fades in with a blur when the grow says: half
// over the item's fade in the bar (the owner: "a little more of a crossfade, but with not full
// cross timing. Maybe like 50% overlap"), from halfway around the notch (a fade to black). Let go,
// it shrinks back into the item the other way round. A picture can hold a moment of either way.
import type { FC, ReactNode } from "react";
import { NowPlayingGrowth, type NowPlayingBox, type NowPlayingHold } from "./nowPlayingGrowth.tsx";
import { NOW_PLAYING_PANEL, NowPlayingPanel } from "./nowPlayingPanel.tsx";
import type { NowPlayingGrow, NowPlayingTrack } from "./nowPlaying.ts";

//
// Constants.
//

/** The space between the bar and the panel. */
const GAP = 8;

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
  /** Where the panel rests, when that is not the middle of the screen (T606). */
  readonly to?: NowPlayingBox;
  readonly screenWidth: number;
  /** The bar's height, in points: the panel rests under it. */
  readonly barHeight: number;
  /** What the panel shows under its head in place of the position (T194); the position if absent. */
  readonly footer?: ReactNode;
  readonly testID: string;
  readonly onHoverChange: (isOver: boolean) => void;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
}

//
// Component.
//

/** Where the panel rests, on a screen of this width with a bar of this height. */
export const nowPlayingPanelBox = (screenWidth: number, barHeight: number): NowPlayingBox => ({
  x: (screenWidth - NOW_PLAYING_PANEL.w) / 2,
  y: barHeight + GAP,
  w: NOW_PLAYING_PANEL.w,
  h: NOW_PLAYING_PANEL.h,
});

export const NowPlayingExpanded: FC<NowPlayingExpandedProps> = props => {
  const { track, isPlaying, elapsed, from, grow, isShown, hold, to, screenWidth, barHeight, footer, testID, onHoverChange, onPrevious, onPlayPause, onNext } = props;

  return (
    <NowPlayingGrowth
      from={from}
      to={to ?? nowPlayingPanelBox(screenWidth, barHeight)}
      grow={grow}
      corners="panel"
      startAnchor={undefined}
      isShown={isShown}
      hold={hold}
      testID={`${testID}-shape`}
      onHoverChange={onHoverChange}
    >
      <NowPlayingPanel track={track} isPlaying={isPlaying} elapsed={elapsed} footer={footer} testID={`${testID}-panel`} onPrevious={onPrevious} onPlayPause={onPlayPause} onNext={onNext} />
    </NowPlayingGrowth>
  );
};
