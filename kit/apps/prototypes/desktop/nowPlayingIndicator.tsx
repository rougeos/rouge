// What is playing, in the middle of the black bar (T313, the owner's choice, A): an item like a
// menu title, in the bar's own height, with the artwork small, the title, the artist in the
// quieter ink and a tiny live level. Drawn over the desktop, its place worked out from the
// screen's width; the bar's own items stay where they are. With the pointer over it (or pressed),
// the item grows into the panel (NowPlayingExpanded), its content cross-fading with a blur into
// the panel's (the owner, 2026-12-21: "the full expanded state could be on hover, and it would
// hide the part that's in the bar"); the panel shrinks back into it when the pointer has left. A
// new track's artwork flips and its text comes in with a blur fade.
//
// In the bar's middle as one system (T194, `center`): the item stays in the bar while a system
// change's overlay shows under it, but the panel does not come out then (the owner, 2026-12-22:
// "expanding now playing should be exclusive with the overlay"); the pointer asking for it is
// told, the panel can be held out, and it shows what it is given in place of the position. With
// the title and the artist cross-fading on their own (NowPlayingTextChangeContext, `separate`),
// the item takes a new text's width on the cross-fade's spring, and stays centered as it does
// (the owner, 2026-12-22: "The layout change on text change is still instant. I said I wanted it
// animated.").
import { useContext, useEffect, useRef, useState, type FC } from "react";
import { native } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Pressable } from "@rouge-kit/components";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NOW_PLAYING_START_PAD, NowPlayingExpanded, nowPlayingPanelBox } from "./nowPlayingExpanded.tsx";
import { nowPlayingFades, nowPlayingGrown } from "./nowPlayingGrowth.tsx";
import { NowPlayingAway } from "./nowPlayingAway.tsx";
import { NowPlayingLevel } from "./nowPlayingLevel.tsx";
import { NowPlayingTextChangeContext, NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { useNowPlayingHover } from "./useNowPlayingHover.ts";
import type { NowPlayingGrow, NowPlayingState, NowPlayingTrack } from "./nowPlaying.ts";
import type { NowPlayingInCenter } from "./bar-center.ts";
import { NOW_PLAYING_MAX, NOW_PLAYING_SMALL_W, type NowPlayingRoom } from "./nowPlayingRoom.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

const S = strings.nowPlaying;

/** The least space between the panel and the screen's side, when the item is not in the middle. */
const PANEL_MARGIN = 12;

/** How much the item blurs as it fades into the panel, in points. */
const AWAY_BLUR = 6;

/** The item's likely size before it is read: a usual title's, or its artwork and level alone. */
const ITEM_GUESS: readonly [number, number] = [236, 22];
const SMALL_GUESS: readonly [number, number] = [NOW_PLAYING_SMALL_W, 22];

//
// Props.
//

interface NowPlayingIndicatorProps {
  readonly state: NowPlayingState;
  readonly track: NowPlayingTrack;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  readonly screenWidth: number;
  /** The bar's height, in points. */
  readonly barHeight: number;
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
  /** The part of the bar it has, among menus that may reach it (T606); absent, the middle. */
  readonly room?: NowPlayingRoom;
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

// The middle of the bar, where the item is centered. What it holds takes a new size, and its place
// in the middle, on the cross-fade's own spring (`animated`: what is inside follows the curve of
// the box it is in), or at once (`instant`, as T313 left it).
const Middle = tiwi.view`
  absolute
  flex
  flex-row
  items-center

  ${{
    resize: {
      animated: `motion-resize`,
      instant: ``,
    },
    align: {
      middle: `justify-center`,
      end: `justify-end`,
    },
  }}
`;

// Under the bar: the panel grows out of its lower edge, and never over a menu's title beside the
// item.
const UnderBar = tiwi.view`
  absolute
  overflow-hidden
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

// The level's place after the title: with the item taking a new width on the spring, it moves on
// that spring itself (a box beside one that grows does not follow it on its own: the frames of
// 2026-12-22 show the artist's place jumping where it had no curve of its own).
const LevelPlace = tiwi.view`
  flex

  ${{
    resize: {
      animated: `motion-resize`,
      instant: ``,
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

export const NowPlayingIndicator: FC<NowPlayingIndicatorProps> = props => {
  const { state, track, elapsed, screenWidth, barHeight, isAnimated, rate, grow, change, hold, center, room, testID, onPrevious, onPlayPause, onNext } = props;
  const isBlocked = center?.isPanelBlocked ?? false;
  const { isHovered, isGrown, isMoving, isItemShown, onItemHover, onGapHover, onPanelHover, onPress } = useNowPlayingHover(grow, isBlocked, center?.isPanelHeld ?? false);
  const isPlaying = state === "playing";
  const isShown = state !== "none";
  // Whether nothing was playing at some point: from then on the item enters with its fade.
  const [hasBeenHidden, setBeenHidden] = useState(!isShown);
  if (!isShown && !hasBeenHidden) setBeenHidden(true);
  const isExpanded = isShown && !isBlocked && (hold ? !hold.isReturning : isHovered);
  const resize = useContext(NowPlayingTextChangeContext) === "separate" ? "animated" : "instant";

  // As one system: whether the panel is asked for (it comes out only when nothing blocks it).
  const onPanelWanted = center?.onPanelWanted;
  const isWanted = isShown && isHovered;
  useEffect(() => {
    onPanelWanted?.(isWanted);
  }, [isWanted]);
  const label = isPlaying ? S.playing(track.title, track.artist) : S.paused(track.title, track.artist);

  // The item's size, read as the pointer comes over it while it is at rest: the panel grows from
  // its box. Until it is read (and in a picture), a likely size.
  const place = useRef<any>(null);
  const look = room?.look ?? "whole";
  const [read, setRead] = useState<{ readonly look: NowPlayingRoom["look"]; readonly size: readonly [number, number] } | undefined>(undefined);
  const size = read?.look === look ? read.size : look === "small" ? SMALL_GUESS : ITEM_GUESS;
  const onPlaceHover = (isOver: boolean) => {
    if (isOver && !isHovered && place.current) {
      const r = native.rect(place.current);
      if (r && r[2] > 0) setRead({ look, size: [r[2], r[3]] });
    }
    onItemHover(isOver);
  };
  // The shape starts as a pill around the item, the bar's height.
  const fromW = size[0] + 2 * NOW_PLAYING_START_PAD;
  const at = room ?? { x: (screenWidth - NOW_PLAYING_MAX) / 2, w: NOW_PLAYING_MAX, align: "middle", look: "whole" };
  const itemX = at.align === "end" ? at.x + at.w - size[0] : at.x + (at.w - size[0]) / 2;
  const from = { x: itemX - NOW_PLAYING_START_PAD, y: 0, w: fromW, h: barHeight };
  // The panel under the item's middle, inside the screen.
  const rest = nowPlayingPanelBox(screenWidth, barHeight);
  const to = room ? { ...rest, x: Math.min(screenWidth - PANEL_MARGIN - rest.w, Math.max(PANEL_MARGIN, itemX + (size[0] - rest.w) / 2)) } : rest;

  // How far it has grown, 0 the item to 1 the panel: live, its end, which its curve moves it to,
  // starting when the shape does; in a picture, the held moment. The item grows with the shape,
  // toward the panel's middle, staying inside it; it fades out at the start of the way out, and
  // back in as the panel's content fades on the way back (when, the grow says).
  const p = hold ? nowPlayingGrown(hold, grow) : isGrown && isShown ? 1 : 0;
  const shown = hold ? nowPlayingFades(hold, grow).item : isItemShown ? 1 : 0;

  // Among menus, everything of the panel's is laid out from the bar's lower edge.
  const top = room ? barHeight : 0;
  const panel = isShown ? (
    <NowPlayingExpanded
      track={track}
      isPlaying={isPlaying}
      elapsed={elapsed}
      from={{ ...from, y: from.y - top }}
      to={{ ...to, y: to.y - top }}
      grow={grow}
      isShown={isExpanded}
      hold={hold}
      screenWidth={screenWidth}
      barHeight={barHeight}
      footer={center?.panelFooter}
      testID={`${testID}-expanded`}
      onHoverChange={onPanelHover}
      onPrevious={onPrevious}
      onPlayPause={onPlayPause}
      onNext={onNext}
    />
  ) : null;

  return (
    <Layer role="none" testID={testID}>
      {room ? <UnderBar role="none" style={{ abs: [0, top], w: screenWidth, h: 2 * to.h }}>{panel}</UnderBar> : panel}
      {isExpanded && !hold ? (
        <Gap role="none" style={{ abs: [to.x, top], w: to.w, h: to.y - top + 1 }} onHoverChange={onGapHover} />
      ) : null}
      {/* Among menus, only the item's own part of the bar: the titles over the panel stay free. */}
      {room && isExpanded && !hold ? (
        <Gap role="none" style={{ abs: [from.x, 0], w: from.w, h: barHeight }} onHoverChange={onGapHover} />
      ) : null}
      <Middle role="none" $resize={resize} $align={at.align} style={{ abs: [at.x, 0], w: at.w, h: barHeight }}>
        {isShown ? (
          <Place ref={place} measure role="none" $enter={hasBeenHidden ? "fade" : "none"} testID={`${testID}-place`} onHoverChange={onPlaceHover}>
            <NowPlayingAway grow={grow} isMoving={isMoving} from={from} to={to} grown={p} shown={shown} blur={grow.hasBlur ? AWAY_BLUR : 0}>
              <Item label={label} popup="dialog" isOpen={isExpanded} testID={`${testID}-item`} onPress={onPress}>
                <NowPlayingArtwork track={track} size={16} flip={change} />
                {look === "whole" ? (
                  <NowPlayingTitle track={track} lines="one" maxWidth={at.w - 16 - 16 - 8 - 8 - 10} isDim={!isPlaying} change={change} testID={`${testID}-text`} />
                ) : null}
                <LevelPlace role="none" $resize={resize} testID={`${testID}-level`}>
                  <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={3} height={12} rate={rate} />
                </LevelPlace>
              </Item>
            </NowPlayingAway>
          </Place>
        ) : null}
      </Middle>
    </Layer>
  );
};
