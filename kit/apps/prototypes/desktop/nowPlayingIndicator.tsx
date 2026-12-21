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
import { LIQUID_MOTION } from "./liquid-motion.ts";
import { NOW_PLAYING_PANEL } from "./nowPlayingPanel.tsx";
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

/** How far the item moves down while it fades, and how much it blurs, in points. */
const AWAY_Y = 10;
const AWAY_BLUR = 6;
/** How long that takes, in seconds (the item's `duration-200`). */
const AWAY_S = 0.2;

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

// While the panel is out: the bar above it and the space between the bar and it, which keep it out.
const Gap = tiwi.view`
  absolute
`;

// The middle of the bar, where the item is centered.
const Middle = tiwi.view`
  absolute
  flex
  flex-row
  items-center
  justify-center
`;

// The item's place: it comes and goes with a blur fade; while the panel is out it moves down
// toward it, fading with a blur, and comes back up the same way (the owner, 2026-12-21: "have the
// content in the bar start moving down and crossblurfade with the pill, opposite on the way
// back"). It stays where it is, so the pointer over it keeps the panel out.
const Place = tiwi.view`
  enter-fade
  exit-fade
  blur-fade
  transition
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
  const { isHovered, onItemHover, onGapHover, onPanelHover, onPress } = useNowPlayingHover();
  const isPlaying = state === "playing";
  const isShown = state !== "none";
  const isExpanded = isShown && (hold ? !hold.isReturning : isHovered);
  // How far the item has gone toward the panel, 0 in the bar to 1 gone: live, its end, which its
  // curve moves it to; in a picture, the share of its 0.2 s reached at the held moment.
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  const away = hold ? (hold.isReturning ? 1 - clamp((hold.at * LIQUID_MOTION.backDuration) / AWAY_S) : clamp((hold.at * LIQUID_MOTION.duration) / AWAY_S)) : isExpanded ? 1 : 0;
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
      {isExpanded && !hold ? (
        <Gap role="none" style={{ abs: [(screenWidth - NOW_PLAYING_PANEL.w) / 2, 0], w: NOW_PLAYING_PANEL.w, h: BAR + LIQUID_MOTION.gap + 1 }} onHoverChange={onGapHover} />
      ) : null}
      <Middle role="none" style={{ abs: [(screenWidth - ITEM_MAX) / 2, 0], w: ITEM_MAX, h: BAR }}>
        {isShown ? (
          <Place role="none" style={{ off: [0, AWAY_Y * away], opacity: 1 - away, blur: AWAY_BLUR * away }} onHoverChange={onItemHover}>
            <Item label={label} popup="dialog" isOpen={isExpanded} testID={`${testID}-item`} onPress={onPress}>
              <NowPlayingArtwork track={track} size={16} flip={change} />
              <NowPlayingTitle track={track} lines="one" maxWidth={ITEM_MAX - 16 - 16 - 8 - 8 - 10} isDim={!isPlaying} change={change} />
              <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={3} height={12} rate={rate} />
            </Item>
          </Place>
        ) : null}
      </Middle>
    </Layer>
  );
};
