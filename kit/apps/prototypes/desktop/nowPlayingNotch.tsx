// What is playing, around a laptop's notch (T313; the owner, 2026-12-21: "we'll need a special case
// for macbooks with notches [...] Maybe more a dynamic island kind of feel, where we show the art
// on the left of the notch and the visualizer on the right"). The notch is the camera's housing in
// the middle of the screen's top edge: black, as the bar is, so it is not seen. The artwork sits
// just before it and the level just after it, the two ends of one item that the notch cuts in
// two. When the track changes, the black under the notch grows down into a pill joined to the
// bar, as wide as what it holds (the artwork, the new title and artist, the level) and no wider,
// for three seconds, then goes back up. The artwork and the level in the bar start moving down
// and cross-fade with a blur into the pill's own (the owner: "the black corners are glitchy, and
// we should crossblurfade the elements: they start moving down, but crossblurfade into the
// pill"), and the other way on the way back. With the pointer over either side (or pressed) the
// notch and its two sides grow into the panel, as an island, as the item does in the bar.
//
// In the bar's middle as one system (T194, `center`): the artwork and the level stay beside the
// notch while a system change's overlay shows under it, but the panel does not come out then, and
// a new track's title waits under the notch until the overlay has gone back, then shows its 3 s.
// The two sides go into the panel and back with the item's own code (NowPlayingAway), on the curve
// the bar's middle gives (the owner, 2026-12-22: "The expand now playing animation is completely
// different in Notch mode, there's no reason why. It should be the same code.").
import { useEffect, useRef, useState, type FC } from "react";
import { native, type HostNode } from "@rouge-kit/react";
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

/** The widest the title is in the pill. */
const TITLE_MAX = 300;

/** How long it shows the title after a change, in milliseconds. */
const SHOW_MS = 3000;

/** How far the artwork and the level in the bar move down as they fade, and how much they blur. */
const AWAY_Y = 8;
const AWAY_BLUR = 5;
/** How much the title blurs when faded out: `blur-fade`, an eighth of its smaller side. */
const CONTENT_BLUR = DROP / 8;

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
  /** Draws the notch's outline, to see where it is (a prototype's aid: a real notch is not seen). */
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

const Outline = tiwi.view`
  absolute
  rounded-b-[10px]
  corner-continuous
  border
  border-white/25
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
// is not seen; down, and as wide as what it holds, while it shows the title. Its size moves in
// 0.15 s with no bounce, as the owner has seen it; its place in the standard motion is T614's.
const Pill = tiwi.view`
  overflow-hidden
  bg-black
  rounded-b-[16px]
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

const Content = tiwi(Row)`
  items-center
  gap-2.5
  px-3

  ${{
    motion: {
      live: `
        enter-fade
        exit-fade
        blur-fade
        duration-200
        ease-out
      `,
      held: ``,
    },
    $defaultVariants: { motion: "live" },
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

// The artwork or the level in the bar, beside the notch: it stays, faded, moved down a little,
// while the pill or the panel holds it.
const Place = tiwi.view`
  absolute
`;

//
// Component.
//

export const NowPlayingNotch: FC<NowPlayingNotchProps> = props => {
  const { state, track, elapsed, screenWidth, notchWidth, hasOutline, isAnimated, rate, grow, titlePace, still, center, testID, onPrevious, onPlayPause, onNext } = props;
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

  // A held moment of the title (T614's round): the pill is part of the way from the notch's width
  // to its content's, which is read once the content of this song has been drawn at its own width.
  const titleHold = still?.title;
  const moment = titleHold && notchTitleMoment(titleHold, titlePace ?? "quick");
  const content = useRef<HostNode | null>(null);
  const [measured, setMeasured] = useState<{ readonly id: string; readonly w: number } | undefined>(undefined);
  const contentW = moment && measured?.id === track.id ? measured.w : undefined;
  const isMeasuring = moment !== undefined && contentW === undefined;
  useEffect(() => {
    if (!isMeasuring) return undefined;
    const t = setInterval(() => {
      const r = content.current ? native.rect(content.current) : undefined;
      if (r && r[2] > 0) setMeasured({ id: track.id, w: r[2] });
    }, 16);
    return () => clearInterval(t);
  }, [isMeasuring, track.id]);
  const pace = moment ? "held" : titlePace;
  const pill = moment
    ? { w: contentW && notchWidth + (contentW - notchWidth) * moment.grown, h: BAR + DROP * moment.grown }
    : isShowingTitle ? { h: BAR + DROP } : { w: notchWidth, h: BAR };
  const contentStyle = moment
    ? { w: contentW, h: DROP, off: [0, BAR], opacity: moment.content, blur: CONTENT_BLUR * (1 - moment.content) }
    : { h: DROP, off: [0, BAR] };

  const sides = notchWidth + 2 * SIDE;
  // The panel grows out of the notch with its two sides, as an island.
  const from = { x: mid - sides / 2, y: 0, w: sides, h: BAR };
  const to = nowPlayingPanelBox(screenWidth);
  // How far it has grown, 0 the notch to 1 the panel: live, its end, which its curve moves it to;
  // in a picture, the held moment. The artwork and the level grow with it, as one item about the
  // notch's middle, toward the panel's middle; they fade out with a blur at the start of the way
  // out and back in only from halfway back. While the pill shows a new title, they move down a
  // little into it and fade instead.
  // Live, it starts when the shape does.
  const p = hold ? nowPlayingGrown(hold, grow) : isGrown && isShown ? 1 : 0;
  const down = moment ? moment.drop : isShowingTitle ? 1 : 0;
  const shown = moment ? 1 - moment.away : Math.min(hold ? nowPlayingFades(hold, grow).item : isItemShown ? 1 : 0, 1 - down);
  // Their blur: a plain fade if the grow says so, but still a blur into the pill (the owner's
  // "crossblurfade").
  const fadeBlur = grow.hasBlur || down ? AWAY_BLUR : 0;
  const barFlip = titleHold && moment && { from: titleHold.from, at: moment.flip };
  const art = { x: mid - notchWidth / 2 - GAP - ART, y: (BAR - ART) / 2 };
  const level = { x: mid + notchWidth / 2 + GAP, y: (BAR - LEVEL_H) / 2 };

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
            <BarFillet side="start" x={0} y={BAR} isShown={isShowingTitle} heldOpacity={moment?.grown} pace={pace} />
          </Corner>
          <Pill role="none" $pace={pace} testID={`${testID}-title`} style={pill}>
            {isShowingTitle ? (
              <Content key={moment ? track.id : "live"} ref={content} measure={moment !== undefined} role="none" $motion={moment ? "held" : "live"} testID={`${testID}-title-content`} style={contentStyle}>
                <NowPlayingArtwork track={track} size={ART} flip={still?.change} />
                <NowPlayingTitle track={track} lines="one" maxWidth={TITLE_MAX} change={still?.change} />
                <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={BANDS} height={LEVEL_H} rate={rate} />
              </Content>
            ) : null}
          </Pill>
          <Corner role="none" style={{ h: BAR + BAR_FILLET }}>
            <BarFillet side="end" x={0} y={BAR} isShown={isShowingTitle} heldOpacity={moment?.grown} pace={pace} />
          </Corner>
        </Shape>
      </Center>
      {isExpanded && !hold ? (
        <Gap role="none" style={{ abs: [to.x, 0], w: to.w, h: to.y + 1 }} onHoverChange={onGapHover} />
      ) : null}
      {isShown ? (
        <>
          <Place role="none" style={{ abs: [art.x, art.y], w: ART, h: ART }}>
            <NowPlayingAway grow={grow} isMoving={moment === undefined} from={from} to={to} grown={p} shown={shown} blur={fadeBlur} center={[art.x + ART / 2, art.y + ART / 2]} size={[ART, ART]} drop={AWAY_Y * down}>
              <NowPlayingArtwork track={track} size={ART} flip={barFlip} />
            </NowPlayingAway>
          </Place>
          <Place role="none" style={{ abs: [level.x, level.y], w: LEVEL_W, h: LEVEL_H }}>
            <NowPlayingAway grow={grow} isMoving={moment === undefined} from={from} to={to} grown={p} shown={shown} blur={fadeBlur} center={[level.x + LEVEL_W / 2, level.y + LEVEL_H / 2]} size={[LEVEL_W, LEVEL_H]} drop={AWAY_Y * down}>
              <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={BANDS} height={LEVEL_H} rate={rate} />
            </NowPlayingAway>
          </Place>
        </>
      ) : null}
      {hasOutline ? <Outline role="none" style={{ abs: [mid - notchWidth / 2, -1], w: notchWidth, h: BAR + 1 }} /> : null}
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
