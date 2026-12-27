// What is playing, in the middle of the bar (T555, step 3; the prototype's NowPlayingIndicator,
// T313, the owner's choice, A, and T194): an item like a menu title, in the bar's own height, with
// the artwork small, the title and the artist in the quieter ink. With the pointer over it
// (or pressed), the item grows into the panel (NowPlayingExpanded), its content fading with a blur
// into the panel's; the panel shrinks back into it when the pointer has left. The item comes in
// with its fade only when something starts after nothing was; shown from the start, it is drawn
// at rest. A new text cross-fades in place, the item taking its width on the spring and staying
// centered (the owner, 2026-12-22: "The layout change on text change is still instant. I said I
// wanted it animated.").
//
// In the bar's middle as one system (T194): the item stays in the bar while a system change's
// pill shows under it, but the panel does not come out then (`isPanelBlocked`); the pointer asking
// for it is told (`onPanelWanted`). A system change while the panel is out takes the panel's place
// in its shape (`overlay`), and the item is back in the bar meanwhile, fading in where it stands.
// Paused, the title is in the quieter ink, and the level's bars are low dots. The level
// (NowPlayingLevels) is after the title; nothing tells it in the running bar until the spectrum
// (step 4). What plays going away with the panel out: the panel goes back first, then the
// item leaves.
//
// On a display with a camera housing (the prototype's NowPlayingNotch, T313; the owner, 2026-12-21: "a
// dynamic island kind of feel, where we show the art on the left of the notch and the visualizer on the
// right") the item goes around the housing: the artwork before it, and the level after it, in a room as
// wide. The rest is the same code: the panel, a change in its place, and the way back (the owner,
// 2026-12-22: "The expand now playing animation is completely different in Notch mode, there's no reason
// why. It should be the same code."). A new song's title shows under the housing for a moment
// (NowPlayingNewSong); the artwork in the bar moves down into it and fades meanwhile.
//
// It takes the pointer by regions (the bar's surface): the item always, the bar above the panel and
// the gap under it while the panel is out, and the panel itself.
import { useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { native } from "@rouge-kit/react";
import { t, type Text } from "@rouge-kit/intl";
import { Pressable } from "@rouge-kit/components";
import type { BarShape } from "./barShape.ts";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingExpanded } from "./nowPlayingExpanded.tsx";
import { NowPlayingLevels } from "./nowPlayingLevels.tsx";
import { NowPlayingNewSong } from "./nowPlayingNewSong.tsx";
import { NowPlayingPanel } from "./nowPlayingPanel.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { useNewSong } from "./useNewSong.ts";
import { useNowPlayingHover } from "./useNowPlayingHover.ts";
import {
  NOW_PLAYING_BLUR,
  NOW_PLAYING_GROW,
  NOW_PLAYING_HOUSING,
  NOW_PLAYING_ITEM_GUESS,
  NOW_PLAYING_ITEM_MAX,
  NOW_PLAYING_NEW_SONG,
  NOW_PLAYING_SPRING,
  NOW_PLAYING_START_PAD,
  nowPlayingCover,
  nowPlayingPanelBox,
  type NowPlaying,
} from "./nowPlaying.ts";
import { overlayBoxes } from "./overlay.ts";

//
// Props.
//

interface NowPlayingItemProps {
  readonly shape: BarShape;
  /** What plays; undefined with nothing to show. */
  readonly nowPlaying: NowPlaying | undefined;
  /** The level of what plays, for the bars beside it; undefined: no bars. */
  readonly levels: readonly number[] | undefined;
  /** A system change's pill holds the space under the bar. */
  readonly isPanelBlocked: boolean;
  /** The position's line is held by the pointer: the panel stays out. */
  readonly isPanelHeld: boolean;
  /** A system change in the panel's place, undefined with none. */
  readonly overlay: ReactNode | undefined;
  /** The panel's lower row. */
  readonly footer: ReactNode;
  readonly testID: string;
  readonly onPanelWanted: (isWanted: boolean) => void;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
}

//
// Style.
//

// As wide as the bar's surface (the screen), read as the pointer comes: the panel's place.
const Layer = tiwi.view`
  absolute
  top-0
  inset-x-0
`;

// While the panel is out: the bar above it and the space between the bar and it, which keep it out.
const Gap = tiwi.view`
  absolute
`;

// The middle of the bar, where the item is centered: drawn from the first frame, with no size to
// read first. What it holds takes a new size, and its place in the middle, on the cross-fade's own
// spring.
const Middle = tiwi.view`
  absolute
  top-0
  inset-x-0
  flex
  flex-row
  items-center
  justify-center
  motion-resize
`;

// The item's place: it comes and goes with a blur fade; while the panel is out it is grown into
// it, faded.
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

// The item's move toward the panel, on the spring while the panel moves, and its fade.
const Away = tiwi.view``;

const AwayFade = tiwi.view`
  flex
  items-center
  justify-center

  ${{
    time: {
      moving: `
        transition
        ease-out
        duration-200
      `,
      still: ``,
    },
  }}
`;

const Item = tiwi(Pressable)`
  flex
  flex-row
  items-center

  ${{
    place: {
      bar: `
        gap-2
        h-[22px]
        px-2
        rounded-md
        corner-continuous
        active:bg-white/12
      `,
      housing: `px-2`,
    },
  }}
`;

// What the camera housing covers.
const Room = tiwi.view``;

// The level's place: after the title, or after the housing in the artwork's room.
const LevelPlace = tiwi.view`
  flex
  flex-row
  shrink-0
  justify-center
  motion-resize

  ${{
    dim: `opacity-60`,
  }}
`;

//
// Functions.
//

/** The item's name for assistive technology: what plays, and whether it is paused. */
const labelOf = (n: NowPlaying): Text =>
  n.artist === undefined
    ? n.isPlaying
      ? t`Now Playing: ${n.title}`
      : t`Paused: ${n.title}`
    : n.isPlaying
      ? t`Now Playing: ${n.title}, ${n.artist}`
      : t`Paused: ${n.title}, ${n.artist}`;

//
// Component.
//

export const NowPlayingItem: FC<NowPlayingItemProps> = props => {
  const { shape, nowPlaying, levels, isPanelBlocked, isPanelHeld, overlay, footer, testID, onPanelWanted, onPrevious, onPlayPause, onNext } = props;
  const { isHovered, isOut, isGrown, isMoving, isItemShown, onItemHover, onGapHover, onPanelHover, onPress } = useNowPlayingHover(isPanelBlocked, isPanelHeld);
  const isShown = nowPlaying !== undefined;
  const isReplaced = overlay !== undefined;
  // The last thing shown, kept while the panel goes back after it has gone.
  const [kept, setKept] = useState(nowPlaying);
  if (nowPlaying !== undefined && nowPlaying !== kept) {
    setKept(nowPlaying);
  }
  // Whether nothing was playing at some point: from then on the item enters with its fade.
  const [hasBeenHidden, setBeenHidden] = useState(!isShown);
  if (!isShown && !hasBeenHidden) {
    setBeenHidden(true);
  }
  const isExpanded = isShown && isOut;
  const { height, housing } = shape;
  const { art, gap } = NOW_PLAYING_HOUSING;
  const hasHousing = housing !== undefined;
  const isNewSongShown = useNewSong(nowPlaying, isPanelBlocked || isReplaced, isExpanded) && hasHousing;

  // What plays going away with the panel out: the item stays, as it was, until the panel has gone
  // back into it, then leaves. The pointer's places are forgotten with it, so that what plays next
  // waits for the pointer to come again.
  const [isKeptAfter, setKeptAfter] = useState(false);
  const wasExpanded = useRef(isExpanded);
  useEffect(() => {
    if (isShown) {
      setKeptAfter(false);
      return undefined;
    }
    onItemHover(false);
    onGapHover(false);
    onPanelHover(false);
    if (!wasExpanded.current) {
      return undefined;
    }
    setKeptAfter(true);
    const gone = setTimeout(() => setKeptAfter(false), NOW_PLAYING_GROW.duration * 1.5);
    return () => clearTimeout(gone);
  }, [isShown]);
  useEffect(() => {
    wasExpanded.current = isExpanded && !isReplaced;
  });
  const drawn = nowPlaying ?? (isKeptAfter ? kept : undefined);

  const isWanted = isShown && isHovered;
  useEffect(() => {
    onPanelWanted(isWanted);
  }, [isWanted]);

  // The item's size and the surface's width, read as the pointer comes over the item, or as it is
  // pressed without one (assistive technology), while it is at rest: the panel grows from the
  // item's box to its place under the middle of the bar. Until they are read, a likely size, and no
  // panel.
  const layer = useRef<any>(null);
  const place = useRef<any>(null);
  const [size, setSize] = useState<readonly [number, number]>(NOW_PLAYING_ITEM_GUESS);
  const [width, setWidth] = useState<number | undefined>(undefined);
  const readPlace = () => {
    if (isHovered) {
      return;
    }
    const r = place.current ? native.rect(place.current) : null;
    if (r && r[2] > 0) {
      setSize([r[2], r[3]]);
    }
    const l = layer.current ? native.rect(layer.current) : null;
    if (l && l[2] > 0) {
      setWidth(l[2]);
    }
  };
  const onPlaceHover = (isOver: boolean) => {
    if (isOver) {
      readPlace();
    }
    onItemHover(isOver);
  };
  const onItemPress = () => {
    readPlace();
    onPress();
  };
  const w = width ?? 0;
  const fromW = size[0] + (hasHousing ? 0 : 2 * NOW_PLAYING_START_PAD);
  const from = { x: (w - fromW) / 2, y: 0, w: fromW, h: height };
  const to = nowPlayingPanelBox(w, height);

  // While a change is in the panel's place the item is where it stands in the bar, and until it has
  // faded out again after it: it fades there, and moves only with a shape that comes from it.
  const [isInPlace, setInPlace] = useState(isReplaced);
  useEffect(() => {
    if (isReplaced) {
      setInPlace(true);
      return undefined;
    }
    const moved = setTimeout(() => setInPlace(false), NOW_PLAYING_GROW.fadeMs);
    return () => clearTimeout(moved);
  }, [isReplaced]);
  const isStill = isReplaced || isInPlace;

  // The item grows with the shape toward the panel's middle, staying inside it, and fades out at
  // the start of the way out, back in as the panel's content fades on the way back.
  const p = isGrown && isExpanded && !isStill && width !== undefined ? 1 : 0;
  const scale = 1 + (to.w / from.w - 1) * p;
  const down = isNewSongShown ? NOW_PLAYING_NEW_SONG.away : 0;
  const away = { off: [(to.x + to.w / 2 - (from.x + from.w / 2)) * p, (to.y + to.h / 2 - (from.y + from.h / 2)) * p + down], scale };
  const shown = (isItemShown || isReplaced) && !isNewSongShown ? 1 : 0;
  // Around a housing no text changes the item's size, so its moves need no moment to start from.
  const isAnimated = isMoving || hasHousing;
  const pill = overlayBoxes(w, height);

  const panelOf = kept === undefined ? null : (
    <NowPlayingPanel nowPlaying={kept} footer={footer} testID={`${testID}-panel`} onPrevious={onPrevious} onPlayPause={onPlayPause} onNext={onNext} />
  );

  return (
    <Layer ref={layer} measure role="none" testID={testID}>
      {kept === undefined ? null : (
        <NowPlayingExpanded
          from={from}
          to={to}
          overlayRest={pill.rest}
          overlayStart={pill.start}
          isShown={isExpanded && width !== undefined}
          overlay={overlay}
          testID={`${testID}-expanded`}
          onHoverChange={onPanelHover}
        >
          {panelOf}
        </NowPlayingExpanded>
      )}
      {hasHousing && drawn !== undefined ? (
        <NowPlayingNewSong nowPlaying={drawn} isShown={isNewSongShown} barHeight={height} housing={housing} testID={`${testID}-new-song`} />
      ) : null}
      {isExpanded && width !== undefined ? <Gap role="none" takesPointer style={{ abs: [to.x, 0], w: to.w, h: to.y + 1 }} onHoverChange={onGapHover} /> : null}
      <Middle role="none" style={{ h: height }}>
        {drawn === undefined ? null : (
          <Place ref={place} measure role="none" $enter={hasBeenHidden ? "fade" : "none"} takesPointer testID={`${testID}-place`} onHoverChange={onPlaceHover}>
            <Away role="none" spring={isAnimated && !isStill ? NOW_PLAYING_SPRING : undefined} style={away}>
              <AwayFade role="none" $time={isAnimated ? "moving" : "still"} style={{ opacity: shown, blur: NOW_PLAYING_BLUR * (1 - shown) }}>
                <Item
                  $place={hasHousing ? "housing" : "bar"}
                  label={labelOf(drawn)}
                  popup="dialog"
                  isOpen={isExpanded && !isReplaced}
                  testID={`${testID}-item`}
                  style={hasHousing ? { h: height } : undefined}
                  onPress={onItemPress}
                >
                  <NowPlayingArtwork cover={nowPlayingCover(drawn)} size={hasHousing ? art : 16} />
                  {hasHousing ? (
                    <Room role="none" style={{ w: housing + 2 * gap }} />
                  ) : (
                    <NowPlayingTitle
                      title={drawn.title}
                      artist={drawn.artist}
                      lines="one"
                      maxWidth={NOW_PLAYING_ITEM_MAX - 16 - 16 - 8 - (levels === undefined ? 0 : art + 8)}
                      isDim={!drawn.isPlaying}
                      testID={`${testID}-text`}
                    />
                  )}
                  {hasHousing || levels !== undefined ? (
                    <LevelPlace role="none" $dim={!drawn.isPlaying} testID={`${testID}-level`} style={{ w: art }}>
                      {levels === undefined ? null : <NowPlayingLevels levels={drawn.isPlaying ? levels : levels.map(() => 0)} />}
                    </LevelPlace>
                  ) : null}
                </Item>
              </AwayFade>
            </Away>
          </Place>
        )}
      </Middle>
    </Layer>
  );
};
