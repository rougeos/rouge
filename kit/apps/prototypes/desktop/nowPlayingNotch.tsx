// What is playing, around a laptop's notch (T313; the owner, 2026-12-21: "we'll need a special case
// for macbooks with notches [...] Maybe more a dynamic island kind of feel, where we show the art
// on the left of the notch and the visualizer on the right"). The notch is the camera's housing in
// the middle of the screen's top edge: black, as the bar is, so it is not seen. The artwork sits
// just before it and the level just after it, the two ends of one item that the notch cuts in
// two. When the track changes, the black under the notch grows down into a pill joined to the
// bar, as wide as what it holds (the artwork, the new title and artist, the level) and no wider,
// for three seconds, then goes back up. It moves as the panel does (T614; the owner, 2026-12-28:
// "Just like with the now playing card, the content should come down as it blurs. And the content
// inside the pill should also come down with it."): what the pill holds hangs from the black's lower
// edge and is as wide as the black at every moment, so it comes down out of the notch with it, its
// blur clearing on the way, and the bar's own artwork and level come down with the black into their
// places in the pill as they fade with a blur; then all of it goes back the same way. With the
// pointer over either side (or pressed) the notch and its two sides grow into the panel, as an
// island, as the item does in the bar.
//
// In the bar's middle as one system (T194, `center`): the artwork and the level stay beside the
// notch while a system change's overlay shows under it, but the panel does not come out then, and
// a new track's title waits under the notch until the overlay has gone back, then shows its 3 s.
// The two sides go into the panel and back with the item's own code (NowPlayingAway), on the curve
// the bar's middle gives (the owner, 2026-12-22: "The expand now playing animation is completely
// different in Notch mode, there's no reason why. It should be the same code.").
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable, Row } from "@rouge-kit/components";
import { BarFillet, BAR_FILLET, type NotchTitlePace } from "./barFillet.tsx";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingExpanded, nowPlayingPanelBox } from "./nowPlayingExpanded.tsx";
import { notchTitleMoment, type NotchTitleHold } from "./notch-title-moment.ts";
import { nowPlayingFades, nowPlayingGrown } from "./nowPlayingGrowth.tsx";
import { NowPlayingAway } from "./nowPlayingAway.tsx";
import { NowPlayingLevel } from "./nowPlayingLevel.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { useNotchTitle } from "./useNotchTitle.ts";
import { useNowPlayingHover } from "./useNowPlayingHover.ts";
import type { NowPlayingGrow, NowPlayingState, NowPlayingTrack } from "./nowPlaying.ts";
import type { NowPlayingInCenter } from "./bar-center.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

const S = strings.nowPlaying;

/** The bar's height: here the notch's too (a real notch sets the bar's height). */
const BAR = 28;

/** The artwork's side, the gap between each side and the notch, the level's bars and height. */
const ART = 18;
const GAP = 10;
const BANDS = 4;
const LEVEL_H = 14;
const LEVEL_W = BANDS * 2 + (BANDS - 1) * 2;
/** Each side's width beside the notch. */
const SIDE = GAP + ART + 8;

/** How far the pill reaches below the bar while it shows the title. */
const DROP = 26;

/** The pill's lower corners at its full drop. Them and the fillets above together are no taller
 *  than what hangs below the bar, at every moment. */
const PILL_RADIUS = 16;

/** The widest the title is in the pill. */
const TITLE_MAX = 300;

/** How long it shows the title after a change, in milliseconds. */
const SHOW_MS = 3000;

/** The space at each end of what the pill holds. */
const PAD = 12;

/** How much the bar's artwork and level blur while faded out, and what the pill holds: the card's
 *  own blurs, in points. */
const AWAY_BLUR = 5;
const TITLE_BLUR = 6;

/** The box the pill is centered in: wide enough for the widest pill. */
const BOX_W = 640;

//
// Props.
//

interface NowPlayingNotchProps {
  readonly state: NowPlayingState;
  readonly track: NowPlayingTrack;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  readonly screenWidth: number;
  /** The notch's width, in points. */
  readonly notchWidth: number;
  /** Draws the notch's outline, to see where it is (a prototype's aid: a real notch is not seen on
   *  the black bar). */
  readonly hasOutline: boolean;
  /** The level moves; off for a picture. */
  readonly isAnimated: boolean;
  /** How many times a second the level reads the spectrum. */
  readonly rate: number;
  /** How the panel grows out of the notch: its time and its curve. */
  readonly grow: NowPlayingGrow;
  /** How fast the black grows around a new song's title (T614's round); 0.15 s when absent. */
  readonly titlePace?: NotchTitlePace;
  /** A picture: the title shown under the notch, a moment of the change, a moment of the panel. */
  readonly still?: {
    readonly isShowingTitle: boolean;
    readonly change?: { readonly from: NowPlayingTrack; readonly at: number };
    readonly hold?: { readonly at: number; readonly isReturning: boolean };
    /** A moment of the title growing or going back, at its speed (T614's round). */
    readonly title?: NotchTitleHold;
  };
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

// The camera's housing: what passes behind it is not seen, as on the real one.
const Housing = tiwi.view`
  absolute
  rounded-b-[10px]
  corner-continuous
  bg-black

  ${{
    outline: {
      yes: `
        border
        border-white/25
      `,
      no: ``,
    },
  }}
`;

// The box that centers the pill under the notch.
const Center = tiwi(Row)`
  absolute
  justify-center
  items-start
`;

// The pill and the inside curves that join it to the bar, which travel with its sides.
const Shape = tiwi(Row)`
  items-start

  ${{
    // T614's round: the three speeds to choose from. The one chosen stays, and this goes.
    pace: {
      quick: `transition`,
      standard: `motion-resize`,
      slow: `spring-smooth`,
      held: ``,
    },
    $defaultVariants: { pace: "quick" },
  }}
`;

const Corner = tiwi.view`
  relative
  w-[10px]
`;

// The black under the notch: as wide as the notch and inside the bar while nothing shows, so it
// is not seen; down, and as wide as what it holds, while it shows the title. What it holds hangs
// from its lower edge, in its middle, and so comes down and goes back with it. Its lower corners
// grow with what hangs below the bar, so that its sides meet the bar upright, where the fillets are.
const Pill = tiwi(Row)`
  justify-center
  items-end
  overflow-hidden
  bg-black
  corner-continuous

  ${{
    // T614's round: the three speeds to choose from. The one chosen stays, and this goes.
    pace: {
      quick: `transition`,
      standard: `motion-resize`,
      slow: `spring-smooth`,
      held: ``,
    },
    $defaultVariants: { pace: "quick" },
  }}
`;

// The place of what the pill holds, at its own width, which is read here.
const Hanger = tiwi.view`
  shrink-0
`;

const Content = tiwi(Row)`
  items-center
  gap-2.5
  px-3

  ${{
    // T614's round: the three speeds to choose from. The one chosen stays, and this goes.
    pace: {
      quick: `transition`,
      standard: `motion-resize`,
      slow: `spring-smooth`,
      held: ``,
    },
  }}
`;

// While the panel is out: the bar above it and the space between the bar and it, which keep it out.
const Gap = tiwi.view`
  absolute
`;

// A side of the notch: the pointer over it brings the panel out, and so does a press.
const Side = tiwi.view`
  absolute
`;

const SidePress = tiwi(Pressable)`
  w-full
  h-full
`;

// The bar's own artwork and level. While a title comes down or goes back they are cut at the bar's
// lower edge: below it there is only the black shape, and what it holds (T614; the owner,
// 2026-12-31: "They should be clipped by the menu bar.").
const Bar = tiwi.view`
  absolute
  top-0
  start-0

  ${{
    clipped: {
      yes: `overflow-hidden`,
      no: ``,
    },
  }}
`;

// The artwork or the level in the bar, beside the notch: it stays, faded, while the pill or the
// panel holds it, moved to its place there.
const Place = tiwi.view`
  absolute

  ${{
    // T614's round: the three speeds to choose from. The one chosen stays, and this goes.
    pace: {
      quick: `transition`,
      standard: `motion-resize`,
      slow: `spring-smooth`,
      held: ``,
    },
  }}
`;

//
// Component.
//

export const NowPlayingNotch: FC<NowPlayingNotchProps> = props => {
  const { state, track, elapsed, screenWidth, notchWidth, hasOutline, isAnimated, rate, grow, titlePace = "quick", still, center, testID, onPrevious, onPlayPause, onNext } = props;
  const isBlocked = center?.isPanelBlocked ?? false;
  const { isHovered, isGrown, isItemShown, onItemHover, onGapHover, onPanelHover, onPress } = useNowPlayingHover(grow, isBlocked, center?.isPanelHeld ?? false);
  const isPlaying = state === "playing";
  const isShown = state !== "none";
  const hold = still?.hold;
  const isExpanded = isShown && !isBlocked && !still?.title && (hold ? !hold.isReturning : isHovered);

  // As one system: whether the panel is asked for (it comes out only when nothing blocks it).
  const onPanelWanted = center?.onPanelWanted;
  const isWanted = isShown && isHovered;
  useEffect(() => {
    onPanelWanted?.(isWanted);
  }, [isWanted]);
  const mid = screenWidth / 2;
  const label = isPlaying ? S.playing(track.title, track.artist) : S.paused(track.title, track.artist);

  // Live: the title shows for a while after each change of track, not when it first appears; while
  // an overlay holds the space under the notch, it waits, and shows once the overlay has gone.
  const [isShowing, setShowing] = useState(false);
  const [isDue, setDue] = useState(false);
  const last = useRef(track.id);
  const showing = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => {
    if (track.id === last.current) return;
    last.current = track.id;
    setDue(true);
  }, [track.id]);
  useEffect(() => {
    if (!isDue || isBlocked) return;
    setDue(false);
    setShowing(true);
    clearTimeout(showing.current);
    showing.current = setTimeout(() => setShowing(false), SHOW_MS);
  }, [isDue, isBlocked]);
  useEffect(() => () => clearTimeout(showing.current), []);
  const isShowingTitle = isShown && !isExpanded && !isBlocked && (still ? still.isShowingTitle : isShowing);

  // The title under the notch: how far it has come down, 0 inside the notch to 1 out; live, its end,
  // which its spring moves it to; in a picture, the held moment, once its width has been read.
  const title = useNotchTitle(isShowingTitle, still !== undefined, track.id, titlePace);
  const moment = still?.title && notchTitleMoment(still.title, titlePace);
  const out = moment ? (title.width === undefined ? 0 : moment.grown) : title.isOut ? 1 : 0;
  const pace = moment ? "held" : titlePace;
  const titleWidth = title.width ?? notchWidth;
  // Its drop, its lower corners and the fillets all come from `out`, and move on the same spring.
  const round = PILL_RADIUS * out;
  const hang = { h: BAR + DROP * out, corners: [0, 0, round, round] as [number, number, number, number] };
  const pill = moment
    ? { w: notchWidth + (titleWidth - notchWidth) * out, ...hang }
    : title.isOut ? hang : { w: notchWidth, ...hang };
  // As wide as the black, as the card's content is: nothing of it is ever outside.
  const start = Math.min(1, notchWidth / titleWidth);
  const hung = { h: DROP, scale: start + (1 - start) * out, opacity: out, blur: TITLE_BLUR * (1 - out) };

  // The bar's artwork turns to the new song's as it starts down with the title, or at once when no
  // title comes.
  const [inBar, setInBar] = useState(track);
  useEffect(() => {
    if (title.isOut || isBlocked || isExpanded) setInBar(track);
  }, [track, title.isOut, isBlocked, isExpanded]);

  const sides = notchWidth + 2 * SIDE;
  // The panel grows out of the notch with its two sides, as an island.
  const from = { x: mid - sides / 2, y: 0, w: sides, h: BAR };
  const to = nowPlayingPanelBox(screenWidth);
  // How far it has grown, 0 the notch to 1 the panel: live, its end, which its curve moves it to;
  // in a picture, the held moment. The artwork and the level grow with it, as one item about the
  // notch's middle, toward the panel's middle; they fade out with a blur at the start of the way
  // out and back in only from halfway back. While the pill shows a new title, they come down into
  // their places in it instead.
  // Live, it starts when the shape does.
  const p = hold ? nowPlayingGrown(hold, grow) : isGrown && isShown ? 1 : 0;
  const shown = Math.min(hold ? nowPlayingFades(hold, grow).item : isItemShown ? 1 : 0, moment ? moment.item : title.isItemShown ? 1 : 0);
  // Their blur: a plain fade if the grow says so, but still a blur into the pill (the owner's
  // "crossblurfade").
  const fadeBlur = grow.hasBlur || isShowingTitle ? AWAY_BLUR : 0;
  const barFlip = still?.title && moment && { from: still.title.from, at: moment.flip };
  const art = { x: mid - notchWidth / 2 - GAP - ART, y: (BAR - ART) / 2 };
  const level = { x: mid + notchWidth / 2 + GAP, y: (BAR - LEVEL_H) / 2 };
  // From their places in the bar to those in the pill, both in the middle of their heights.
  const down = (BAR + DROP) / 2;
  const artDown = [(mid - titleWidth / 2 + PAD - art.x) * out, down * out];
  const levelDown = [(mid + titleWidth / 2 - PAD - LEVEL_W - level.x) * out, down * out];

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
          hold={hold}
          screenWidth={screenWidth}
          footer={center?.panelFooter}
          testID={`${testID}-expanded`}
          onHoverChange={onPanelHover}
          onPrevious={onPrevious}
          onPlayPause={onPlayPause}
          onNext={onNext}
        />
      ) : null}
      <Center role="none" style={{ abs: [mid - BOX_W / 2, 0], w: BOX_W }}>
        <Shape role="none" $pace={pace}>
          <Corner role="none" style={{ h: BAR + BAR_FILLET }}>
            <BarFillet side="start" y={BAR} grown={out} pace={pace} />
          </Corner>
          <Pill role="none" $pace={pace} testID={`${testID}-title`} style={pill}>
            {title.isDrawn ? (
              <Hanger key={moment ? track.id : "live"} ref={title.box} measure role="none" testID={`${testID}-title-place`}>
                <Content role="none" $pace={pace} testID={`${testID}-title-content`} style={hung}>
                  <NowPlayingArtwork track={track} size={ART} flip={still?.change} />
                  <NowPlayingTitle track={track} lines="one" maxWidth={TITLE_MAX} change={still?.change} />
                  <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={BANDS} height={LEVEL_H} rate={rate} />
                </Content>
              </Hanger>
            ) : null}
          </Pill>
          <Corner role="none" style={{ h: BAR + BAR_FILLET }}>
            <BarFillet side="end" y={BAR} grown={out} pace={pace} />
          </Corner>
        </Shape>
      </Center>
      {isExpanded && !hold ? (
        <Gap role="none" style={{ abs: [to.x, 0], w: to.w, h: to.y + 1 }} onHoverChange={onGapHover} />
      ) : null}
      {isShown ? (
        // Not while the panel is out, which they grow into.
        <Bar role="none" $clipped={title.isDrawn && !isExpanded ? "yes" : "no"} style={{ w: screenWidth, h: BAR }}>
          <Place role="none" $pace={pace} testID={`${testID}-bar-art`} style={{ abs: [art.x, art.y], w: ART, h: ART, off: artDown }}>
            <NowPlayingAway grow={grow} isMoving={moment === undefined} from={from} to={to} grown={p} shown={shown} blur={fadeBlur} center={[art.x + ART / 2, art.y + ART / 2]} size={[ART, ART]}>
              <NowPlayingArtwork track={still ? track : inBar} size={ART} flip={barFlip} />
            </NowPlayingAway>
          </Place>
          <Place role="none" $pace={pace} testID={`${testID}-bar-level`} style={{ abs: [level.x, level.y], w: LEVEL_W, h: LEVEL_H, off: levelDown }}>
            <NowPlayingAway grow={grow} isMoving={moment === undefined} from={from} to={to} grown={p} shown={shown} blur={fadeBlur} center={[level.x + LEVEL_W / 2, level.y + LEVEL_H / 2]} size={[LEVEL_W, LEVEL_H]}>
              <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={BANDS} height={LEVEL_H} rate={rate} />
            </NowPlayingAway>
          </Place>
        </Bar>
      ) : null}
      <Housing role="none" $outline={hasOutline ? "yes" : "no"} style={{ abs: [mid - notchWidth / 2, -1], w: notchWidth, h: BAR + 1 }} />
      {isShown ? (
        <>
          <Side role="none" style={{ abs: [mid - sides / 2, 0], w: SIDE, h: BAR }} onHoverChange={onItemHover}>
            <SidePress label={label} popup="dialog" isOpen={isExpanded} testID={`${testID}-art`} onPress={onPress} />
          </Side>
          <Side role="none" style={{ abs: [mid + sides / 2 - SIDE, 0], w: SIDE, h: BAR }} onHoverChange={onItemHover}>
            <SidePress label={label} popup="dialog" isOpen={isExpanded} testID={`${testID}-level`} onPress={onPress} />
          </Side>
        </>
      ) : null}
    </Layer>
  );
};
