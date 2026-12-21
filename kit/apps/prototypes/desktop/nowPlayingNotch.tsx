// What is playing, around a laptop's notch (T313; the owner, 2026-12-21: "we'll need a special case
// for macbooks with notches [...] Maybe more a dynamic island kind of feel, where we show the art
// on the left of the notch and the visualizer on the right"). The notch is the camera's housing in
// the middle of the screen's top edge: black, as the bar is, so it is not seen. The artwork sits
// just before it and the level just after it, the two ends of one item that the notch cuts in
// two. When the track changes, the black under the notch grows down a little, joined to the bar,
// and the artwork and the level move down into it on either side of the new title and artist, for
// three seconds, then all go back up (the owner: "something more subtle, maybe the option 'title
// under notch' you have, but with the art and visualizer moved too"). With the pointer over either
// side (or pressed) the panel comes out under the notch with the overlays' liquid motion, as in
// the bar, and the artwork and the level leave.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable } from "@rouge-kit/components";
import { BarFillet, BAR_FILLET } from "./barFillet.tsx";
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

/** How far the black under the notch reaches below the bar while it shows the title, and the
 *  inset of the artwork and the level from its ends there. */
const DROP = 26;
const INSET = 12;
/** How much wider than the notch with its two sides it is then, for the title. */
const WIDEN = 32;

/** How long it shows the title after a change, in milliseconds. */
const SHOW_MS = 3000;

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

// The black that grows down under the notch: as wide as the notch and in the bar while still,
// so it is not seen; down and a little wider than the notch with its two sides while it shows the title.
const Drop = tiwi.view`
  absolute
  bg-black
  rounded-b-[16px]
  corner-continuous
  transition
  spring-smooth
`;

const Title = tiwi.view`
  absolute
  flex
  flex-row
  items-center
  justify-center
  enter-fade
  exit-fade
  blur-fade
  duration-200
  ease-out
`;

// The notch and its two sides: once the panel is out, the pointer here keeps it out.
const Band = tiwi.view`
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

// The artwork and the level: beside the notch in the bar, or down in the black under it.
const Mover = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  transition
  spring-smooth
`;

const Fade = tiwi.view`
  enter-fade
  exit-fade
  blur-fade
  duration-200
  ease-out
`;

//
// Component.
//

export const NowPlayingNotch: FC<NowPlayingNotchProps> = props => {
  const { state, track, elapsed, screenWidth, notchWidth, hasOutline, isAnimated, rate, still, testID, onPrevious, onPlayPause, onNext } = props;
  const { isHovered, onItemHover, onBandHover, onPanelHover, onPress } = useNowPlayingHover();
  const isPlaying = state === "playing";
  const isShown = state !== "none";
  const hold = still?.hold;
  const isExpanded = isShown && (hold ? !hold.isReturning : isHovered);
  const mid = screenWidth / 2;
  const label = isPlaying ? S.playing(track.title, track.artist) : S.paused(track.title, track.artist);

  // Live: the title shows for a while after each change of track, not when it first appears.
  const [isShowing, setShowing] = useState(false);
  const last = useRef(track.id);
  useEffect(() => {
    if (track.id === last.current) return;
    last.current = track.id;
    setShowing(true);
    const t = setTimeout(() => setShowing(false), SHOW_MS);
    return () => clearTimeout(t);
  }, [track.id]);
  const isShowingTitle = isShown && !isExpanded && (still ? still.isShowingTitle : isShowing);

  const sides = notchWidth + 2 * SIDE;
  const wide = sides + WIDEN;
  const drop = isShowingTitle ? { w: wide, h: BAR + DROP } : { w: notchWidth, h: BAR };
  const art: [number, number] = isShowingTitle ? [mid - wide / 2 + INSET, BAR + (DROP - ART) / 2] : [mid - notchWidth / 2 - GAP - ART, (BAR - ART) / 2];
  const level: [number, number] = isShowingTitle ? [mid + wide / 2 - INSET - LEVEL_W, BAR + (DROP - LEVEL_H) / 2] : [mid + notchWidth / 2 + GAP, (BAR - LEVEL_H) / 2];
  const titleW = wide - 2 * (INSET + ART + 10);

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
      {isShowingTitle ? (
        <>
          <BarFillet side="start" x={mid - drop.w / 2 - BAR_FILLET} y={BAR} />
          <BarFillet side="end" x={mid + drop.w / 2} y={BAR} />
        </>
      ) : null}
      <Drop role="none" style={{ abs: [mid - drop.w / 2, 0], w: drop.w, h: drop.h }} />
      {isShowingTitle ? (
        <Title role="none" style={{ abs: [mid - titleW / 2, BAR + (DROP - 18) / 2], w: titleW, h: 18 }}>
          <NowPlayingTitle track={track} lines="one" maxWidth={titleW} change={still?.change} />
        </Title>
      ) : null}
      {isShown ? (
        <>
          <Mover role="none" style={{ abs: art, w: ART, h: ART }}>
            {!isExpanded ? <Fade role="none"><NowPlayingArtwork track={track} size={ART} flip={still?.change} /></Fade> : null}
          </Mover>
          <Mover role="none" style={{ abs: level, w: LEVEL_W, h: LEVEL_H }}>
            {!isExpanded ? <Fade role="none"><NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={BANDS} height={LEVEL_H} rate={rate} /></Fade> : null}
          </Mover>
        </>
      ) : null}
      {hasOutline ? <Outline role="none" style={{ abs: [mid - notchWidth / 2, -1], w: notchWidth, h: BAR + 1 }} /> : null}
      <Band role="none" style={{ abs: [mid - sides / 2, 0], w: sides, h: BAR }} onHoverChange={onBandHover}>
        {isShown && !isExpanded ? (
          <>
            <Side role="none" style={{ abs: [0, 0], w: SIDE, h: BAR }} onHoverChange={onItemHover}>
              <SidePress label={label} popup="dialog" isOpen={false} testID={`${testID}-art`} onPress={onPress} />
            </Side>
            <Side role="none" style={{ abs: [sides - SIDE, 0], w: SIDE, h: BAR }} onHoverChange={onItemHover}>
              <SidePress label={label} popup="dialog" isOpen={false} testID={`${testID}-level`} onPress={onPress} />
            </Side>
          </>
        ) : null}
      </Band>
    </Layer>
  );
};
