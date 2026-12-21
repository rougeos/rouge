// What is playing, in the middle of the black bar (T313, the owner's choice, A): an item like a
// menu title, in the bar's own height, with the artwork small, the title, the artist in the
// quieter ink and a tiny live level. Drawn over the desktop, its place worked out from the
// screen's width; the bar's own items stay where they are. With the pointer over it (or pressed),
// the panel comes out of the bar under it with the overlays' liquid motion (NowPlayingExpanded)
// and the item leaves the bar, each with a blur fade, so the one turns into the other (the owner,
// 2026-12-21: "the full expanded state could be on hover, and it would hide the part that's in the
// bar"); the panel goes back when the pointer has left both. A new track's artwork flips and its
// text comes in with a blur fade.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable } from "@rouge-kit/components";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingExpanded } from "./nowPlayingExpanded.tsx";
import { NowPlayingLevel } from "./nowPlayingLevel.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { useNowPlayingHover } from "./useNowPlayingHover.ts";
import type { NowPlayingState, NowPlayingTrack } from "./nowPlaying.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

const S = strings.nowPlaying;

/** The bar's height (the desktop's, T133). */
const BAR = 28;

/** The widest the item is in the bar. */
const ITEM_MAX = 380;

//
// Props.
//

interface NowPlayingIndicatorProps {
  readonly state: NowPlayingState;
  readonly track: NowPlayingTrack;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  readonly screenWidth: number;
  /** The level moves; off for a picture. */
  readonly isAnimated: boolean;
  /** How many times a second the level reads the spectrum. */
  readonly rate: number;
  /** A picture of a track change at a share of it (NowPlayingTitle). */
  readonly change?: { readonly from: NowPlayingTrack; readonly at: number };
  /** A picture of the panel coming out or going back, at a share of it. */
  readonly hold?: { readonly at: number; readonly isReturning: boolean };
  readonly testID: string;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
}

//
// Style.
//

const Layer = tiwi.view`
  absolute
  top-0
  start-0
`;

// The middle of the bar, where the item is centered; it keeps the panel out while the pointer is
// in it, once the item has left.
const Band = tiwi.view`
  absolute
  flex
  flex-row
  items-center
  justify-center
`;

const Hover = tiwi.view`
  enter-fade
  exit-fade
  blur-fade
  duration-200
  ease-out
`;

const Item = tiwi(Pressable)`
  flex
  flex-row
  items-center
  gap-2
  h-[22px]
  px-2
  rounded-md
  corner-continuous
  active:bg-white/12
`;

//
// Component.
//

export const NowPlayingIndicator: FC<NowPlayingIndicatorProps> = props => {
  const { state, track, elapsed, screenWidth, isAnimated, rate, change, hold, testID, onPrevious, onPlayPause, onNext } = props;
  const { isHovered, onItemHover, onBandHover, onPanelHover, onPress } = useNowPlayingHover();
  const isPlaying = state === "playing";
  const isShown = state !== "none";
  const isExpanded = isShown && (hold ? !hold.isReturning : isHovered);
  const label = isPlaying ? S.playing(track.title, track.artist) : S.paused(track.title, track.artist);

  return (
    <Layer role="none" testID={testID}>
      {isShown ? (
        <NowPlayingExpanded
          track={track}
          isPlaying={isPlaying}
          elapsed={elapsed}
          isShown={isExpanded}
          hold={hold}
          screenWidth={screenWidth}
          testID={`${testID}-expanded`}
          onHoverChange={onPanelHover}
          onPrevious={onPrevious}
          onPlayPause={onPlayPause}
          onNext={onNext}
        />
      ) : null}
      <Band role="none" style={{ abs: [(screenWidth - ITEM_MAX) / 2, 0], w: ITEM_MAX, h: BAR }} onHoverChange={onBandHover}>
        {isShown && !isExpanded ? (
          <Hover role="none" onHoverChange={onItemHover}>
            <Item label={label} popup="dialog" isOpen={false} testID={`${testID}-item`} onPress={onPress}>
              <NowPlayingArtwork track={track} size={16} flip={change} />
              <NowPlayingTitle track={track} lines="one" maxWidth={ITEM_MAX - 16 - 16 - 8 - 8 - 10} isDim={!isPlaying} change={change} />
              <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={3} height={12} rate={rate} />
            </Item>
          </Hover>
        ) : null}
      </Band>
    </Layer>
  );
};
