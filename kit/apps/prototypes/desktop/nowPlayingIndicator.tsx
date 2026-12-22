// What is playing, in the middle of the black bar (T313, the owner's choice, A): an item like a
// menu title, in the bar's own height, with the artwork small, the title, the artist in the
// quieter ink and a tiny live level. Drawn over the desktop, its place worked out from the
// screen's width; the bar's own items stay where they are. With the pointer over it (or pressed),
// the item grows into the panel (NowPlayingExpanded), its content cross-fading with a blur into
// the panel's (the owner, 2026-12-21: "the full expanded state could be on hover, and it would
// hide the part that's in the bar"); the panel shrinks back into it when the pointer has left. A
// new track's artwork flips and its text comes in with a blur fade.
//
// In the bar's middle as one system (T194, `center`): the item can be given away to a system
// change's overlay, fading out and growing toward the overlay's pill as it does into the panel;
// the panel can be held out, and shows what it is given in place of the position.
import { useEffect, useLayoutEffect, useRef, useState, type FC } from "react";
import { native } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Pressable } from "@rouge-kit/components";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NOW_PLAYING_START_PAD, NowPlayingExpanded, nowPlayingPanelBox } from "./nowPlayingExpanded.tsx";
import { nowPlayingFades, nowPlayingGrown } from "./nowPlayingGrowth.tsx";
import { NowPlayingFade } from "./nowPlayingFade.tsx";
import { NowPlayingLevel } from "./nowPlayingLevel.tsx";
import { NowPlayingMover } from "./nowPlayingMover.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { useNowPlayingHover } from "./useNowPlayingHover.ts";
import type { NowPlayingGrow, NowPlayingState, NowPlayingTrack } from "./nowPlaying.ts";
import type { NowPlayingInCenter } from "./bar-center.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

const S = strings.nowPlaying;

/** The bar's height (the desktop's, T133). */
const BAR = 28;

/** The widest the item is in the bar. */
const ITEM_MAX = 380;

/** How much the item blurs as it fades into the panel, in points. */
const AWAY_BLUR = 6;

/** The item's likely size before it is read: a usual title's. */
export const NOW_PLAYING_ITEM_GUESS: readonly [number, number] = [236, 22];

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
  /** How the panel grows out of the item: its time and its curve. */
  readonly grow: NowPlayingGrow;
  /** A picture of a track change at a share of it (NowPlayingTitle). */
  readonly change?: { readonly from: NowPlayingTrack; readonly at: number };
  /** A picture of the panel coming out or going back, at a share of it. */
  readonly hold?: { readonly at: number; readonly isReturning: boolean };
  /** As a part of the bar's middle with the system overlays (T194); absent, as T313 left it. */
  readonly center?: NowPlayingInCenter;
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

// The item's place: it comes and goes with a blur fade; while the panel is out it is grown into
// it, faded. It stays in the bar, so the pointer over it keeps the panel out. It enters only when
// something starts playing after nothing was: shown from the start, it is drawn at rest (as
// CrossFade's first layer is).
const Place = tiwi.view`
  exit-fade
  blur-fade

  ${{
    enter: {
      fade: `enter-fade`,
      none: ``,
    },
  }}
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

/** The box the panel (or an overlay taking the item's place) grows from: a pill around the item,
 *  the bar's height. */
export const nowPlayingItemBox = (screenWidth: number, itemWidth: number) => {
  const w = itemWidth + 2 * NOW_PLAYING_START_PAD;
  return { x: (screenWidth - w) / 2, y: 0, w, h: BAR };
};

export const NowPlayingIndicator: FC<NowPlayingIndicatorProps> = props => {
  const { state, track, elapsed, screenWidth, isAnimated, rate, grow, change, hold, center, testID, onPrevious, onPlayPause, onNext } = props;
  const away = center?.away;
  const isAway = away !== undefined;
  const { isHovered, isGrown, isMoving, isItemShown, onItemHover, onGapHover, onPanelHover, onPress } = useNowPlayingHover(grow, isAway, center?.isPanelHeld ?? false);
  const isPlaying = state === "playing";
  const isShown = state !== "none";
  // Whether nothing was playing at some point: from then on the item enters with its fade.
  const [hasBeenHidden, setBeenHidden] = useState(!isShown);
  if (!isShown && !hasBeenHidden) setBeenHidden(true);
  const isExpanded = isShown && !isAway && (hold ? !hold.isReturning : isHovered);
  const label = isPlaying ? S.playing(track.title, track.artist) : S.paused(track.title, track.artist);

  // The item's size, read as the pointer comes over it while it is at rest: the panel grows from
  // its box. Until it is read (and in a picture), a likely size.
  const place = useRef<any>(null);
  const [size, setSize] = useState<readonly [number, number]>(NOW_PLAYING_ITEM_GUESS);
  const onPlaceHover = (isOver: boolean) => {
    // Away to an overlay, the pointer's arrival does nothing (it leaves as usual).
    if (isOver && isAway) {
      return;
    }
    if (isOver && !isHovered && place.current) {
      const r = native.rect(place.current);
      if (r && r[2] > 0) setSize([r[2], r[3]]);
    }
    onItemHover(isOver);
  };
  // The shape starts as a pill around the item, the bar's height.
  const from = nowPlayingItemBox(screenWidth, size[0]);
  // Away, the item moves toward the overlay's box, or stays where it is.
  const to = away ? (away.to ?? from) : nowPlayingPanelBox(screenWidth);

  // As one system: the box an overlay grows from, read as the item goes away and as it comes
  // back (it is drawn at rest then, faded or not), and whether the panel is out.
  const onItemBox = center?.onItemBox;
  useLayoutEffect(() => {
    if (!onItemBox) {
      return;
    }
    const r = place.current ? native.rect(place.current) : null;
    const isRead = r !== null && r !== undefined && r[2] > 0;
    if (isRead) {
      setSize([r[2], r[3]]);
    }
    onItemBox(nowPlayingItemBox(screenWidth, isRead ? r[2] : size[0]));
  }, [isAway, isShown, track.id, screenWidth]);
  const onExpandedChange = center?.onExpandedChange;
  useEffect(() => {
    onExpandedChange?.(isExpanded);
  }, [isExpanded]);

  // How far it has grown, 0 the item to 1 the panel: live, its end, which its curve moves it to,
  // starting when the shape does; in a picture, the held moment. The item grows with the shape,
  // toward the panel's middle, staying inside it; it fades out at the start of the way out, and
  // back in as the panel's content fades on the way back (when, the grow says).
  const p = hold ? nowPlayingGrown(hold, grow) : isGrown && isShown ? 1 : 0;
  const shown = hold ? nowPlayingFades(hold, grow).item : isItemShown ? 1 : 0;
  const moveStyle = {
    off: [(to.x + to.w / 2 - (from.x + from.w / 2)) * p, (to.y + to.h / 2 - (from.y + from.h / 2)) * p],
    scale: 1 + (to.w / from.w - 1) * p,
  };

  return (
    <Layer role="none" testID={testID}>
      {isShown ? (
        <NowPlayingExpanded
          track={track}
          isPlaying={isPlaying}
          elapsed={elapsed}
          from={from}
          grow={grow}
          isShown={isExpanded}
          hold={isAway ? undefined : hold}
          screenWidth={screenWidth}
          footer={center?.panelFooter}
          testID={`${testID}-expanded`}
          onHoverChange={onPanelHover}
          onPrevious={onPrevious}
          onPlayPause={onPlayPause}
          onNext={onNext}
        />
      ) : null}
      {isExpanded && !hold ? (
        <Gap role="none" style={{ abs: [to.x, 0], w: to.w, h: to.y + 1 }} onHoverChange={onGapHover} />
      ) : null}
      <Middle role="none" style={{ abs: [(screenWidth - ITEM_MAX) / 2, 0], w: ITEM_MAX, h: BAR }}>
        {isShown ? (
          <Place ref={place} measure role="none" $enter={hasBeenHidden ? "fade" : "none"} onHoverChange={onPlaceHover}>
            <NowPlayingMover grow={grow} isMoving={isMoving} style={moveStyle}>
              <NowPlayingFade isMoving={isMoving} shown={shown} time={isItemShown ? grow.closing.in : grow.opening.out} blur={grow.hasBlur ? AWAY_BLUR : 0}>
                <Item label={label} popup="dialog" isOpen={isExpanded} testID={`${testID}-item`} onPress={() => (isAway ? undefined : onPress())}>
                  <NowPlayingArtwork track={track} size={16} flip={change} />
                  <NowPlayingTitle track={track} lines="one" maxWidth={ITEM_MAX - 16 - 16 - 8 - 8 - 10} isDim={!isPlaying} change={change} />
                  <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={3} height={12} rate={rate} />
                </Item>
              </NowPlayingFade>
            </NowPlayingMover>
          </Place>
        ) : null}
      </Middle>
    </Layer>
  );
};
