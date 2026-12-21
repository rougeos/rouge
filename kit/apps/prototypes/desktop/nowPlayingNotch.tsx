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
// panel comes out under the notch with the overlays' liquid motion, as in the bar.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable, Row } from "@rouge-kit/components";
import { BarFillet, BAR_FILLET } from "./barFillet.tsx";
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

/** How long it shows the title after a change, and when, once the pill is nearly out, the track
 *  in it changes, in milliseconds. */
const SHOW_MS = 3000;
const SWITCH_MS = 300;

/** How far the artwork and the level in the bar move down as they fade, how much they blur, and
 *  how long that takes (the `duration-200` of their place). */
const AWAY_Y = 8;
const AWAY_BLUR = 5;
const AWAY_S = 0.2;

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
  /** A picture: the title shown under the notch, a moment of the change, a moment of the panel. */
  readonly still?: {
    readonly isShowingTitle: boolean;
    readonly change?: { readonly from: NowPlayingTrack; readonly at: number };
    readonly hold?: { readonly at: number; readonly isReturning: boolean };
  };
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
  transition
  spring-smooth
`;

const Corner = tiwi.view`
  relative
  w-[10px]
`;

// The black under the notch: as wide as the notch and inside the bar while nothing shows, so it
// is not seen; down, and as wide as what it holds, while it shows the title. Its size moves on a
// spring with no bounce.
const Pill = tiwi.view`
  overflow-hidden
  bg-black
  rounded-b-[16px]
  corner-continuous
  transition
  spring-smooth
`;

const Content = tiwi(Row)`
  items-center
  gap-2.5
  px-3
  enter-fade
  exit-fade
  blur-fade
  duration-200
  ease-out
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
  flex
  items-center
  justify-center
  transition
  duration-200
  ease-out
`;

//
// Component.
//

export const NowPlayingNotch: FC<NowPlayingNotchProps> = props => {
  const { state, track, elapsed, screenWidth, notchWidth, hasOutline, isAnimated, rate, still, testID, onPrevious, onPlayPause, onNext } = props;
  const { isHovered, onItemHover, onGapHover, onPanelHover, onPress } = useNowPlayingHover();
  const isPlaying = state === "playing";
  const isShown = state !== "none";
  const hold = still?.hold;
  const isExpanded = isShown && (hold ? !hold.isReturning : isHovered);
  const mid = screenWidth / 2;
  const label = isPlaying ? S.playing(track.title, track.artist) : S.paused(track.title, track.artist);

  // Live: the title shows for a while after each change of track, not when it first appears. The
  // pill comes out with the track that was playing, and only then does it change to the new one
  // (the owner, 2026-12-21: "on previous next: expand first, then switch the track title/art").
  const [isShowing, setShowing] = useState(false);
  const [shown, setShown] = useState(track);
  const last = useRef(track.id);
  useEffect(() => {
    if (track.id === last.current) return undefined;
    last.current = track.id;
    setShowing(true);
    const switching = setTimeout(() => setShown(track), SWITCH_MS);
    const done = setTimeout(() => setShowing(false), SHOW_MS);
    return () => {
      clearTimeout(switching);
      clearTimeout(done);
    };
  }, [track.id]);
  // A picture shows the new track: its moment of the change is held by `still.change`.
  const inPill = still ? track : shown;
  const isShowingTitle = isShown && !isExpanded && (still ? still.isShowingTitle : isShowing);

  // How far the bar's artwork and level have gone, 0 in the bar to 1 gone: live, their end, which
  // their curve moves them to; in a picture of the panel, the share reached at the held moment.
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  const away = hold
    ? hold.isReturning
      ? 1 - clamp((hold.at * LIQUID_MOTION.backDuration) / AWAY_S)
      : clamp((hold.at * LIQUID_MOTION.duration) / AWAY_S)
    : isShowingTitle || isExpanded
      ? 1
      : 0;
  const placeStyle = (x: number, y: number, w: number, h: number) => ({ abs: [x, y + AWAY_Y * away] as [number, number], w, h, opacity: 1 - away, blur: AWAY_BLUR * away });
  const sides = notchWidth + 2 * SIDE;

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
      <Center role="none" style={{ abs: [mid - BOX_W / 2, 0], w: BOX_W }}>
        <Shape role="none">
          <Corner role="none" style={{ h: BAR + BAR_FILLET }}>
            <BarFillet side="start" x={0} y={BAR} isShown={isShowingTitle} />
          </Corner>
          <Pill role="none" style={isShowingTitle ? { h: BAR + DROP } : { w: notchWidth, h: BAR }}>
            {isShowingTitle ? (
              <Content role="none" style={{ h: DROP, off: [0, BAR] }}>
                <NowPlayingArtwork track={inPill} size={ART} flip={still?.change} />
                <NowPlayingTitle track={inPill} lines="one" maxWidth={TITLE_MAX} change={still?.change} />
                <NowPlayingLevel track={inPill} isPlaying={isPlaying} isAnimated={isAnimated} bands={BANDS} height={LEVEL_H} rate={rate} />
              </Content>
            ) : null}
          </Pill>
          <Corner role="none" style={{ h: BAR + BAR_FILLET }}>
            <BarFillet side="end" x={0} y={BAR} isShown={isShowingTitle} />
          </Corner>
        </Shape>
      </Center>
      {isExpanded && !hold ? (
        <Gap role="none" style={{ abs: [mid - NOW_PLAYING_PANEL.w / 2, 0], w: NOW_PLAYING_PANEL.w, h: BAR + LIQUID_MOTION.gap + 1 }} onHoverChange={onGapHover} />
      ) : null}
      {isShown ? (
        <>
          <Place role="none" style={placeStyle(mid - notchWidth / 2 - GAP - ART, (BAR - ART) / 2, ART, ART)}>
            <NowPlayingArtwork track={track} size={ART} />
          </Place>
          <Place role="none" style={placeStyle(mid + notchWidth / 2 + GAP, (BAR - LEVEL_H) / 2, LEVEL_W, LEVEL_H)}>
            <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={BANDS} height={LEVEL_H} rate={rate} />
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
