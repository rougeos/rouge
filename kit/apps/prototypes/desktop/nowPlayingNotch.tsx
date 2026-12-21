// What is playing, around a laptop's notch (T313; the owner, 2026-12-21: "we'll need a special case
// for macbooks with notches [...] Maybe more a dynamic island kind of feel, where we show the art
// on the left of the notch and the visualizer on the right, and when the song changes it expands
// for just a little bit under the notch so that we can see the title"). The notch is the camera's
// housing in the middle of the screen's top edge: black, as the bar is, so it is not seen. The
// artwork sits just before it and the level just after it, the two ends of one item that the notch
// cuts in two. When the track changes, the black under the notch grows down and a little wider
// for three seconds, joined to the bar, to show the new title and artist, then goes back up. A
// press on either side opens the panel, joined under the notch. Nothing changes on hover.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable } from "@rouge-kit/components";
import { BarFillet, BAR_FILLET } from "./barFillet.tsx";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingLevel } from "./nowPlayingLevel.tsx";
import { NOW_PLAYING_PANEL_W, NowPlayingPanel } from "./nowPlayingPanel.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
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

/** The black under the notch while it shows the title: how far it reaches below the bar, and how
 *  much wider than the notch with its two sides it is. */
const DROP = 40;
const WIDEN = 40;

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
  readonly isOpen: boolean;
  readonly screenWidth: number;
  /** The notch's width, in points. */
  readonly notchWidth: number;
  /** Draws the notch's outline, to see where it is (a prototype's aid: a real notch is not seen). */
  readonly hasOutline: boolean;
  /** The level moves; off for a picture. */
  readonly isAnimated: boolean;
  /** How many times a second the level reads the spectrum. */
  readonly rate: number;
  /** A picture: the title shown under the notch, and a moment of the change. */
  readonly still?: { readonly isShowingTitle: boolean; readonly change?: { readonly from: NowPlayingTrack; readonly at: number } };
  readonly testID: string;
  readonly onToggle: () => void;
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
// so it is not seen; down and wider while it shows the title.
const Drop = tiwi.view`
  absolute
  overflow-hidden
  bg-black
  rounded-b-[18px]
  corner-continuous
  transition
  spring-smooth
`;

const DropTitle = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  enter-fade
  exit-fade
  blur-fade
  duration-200
  ease-out
`;

// Its two ends, one item cut in two by the notch: a press on either opens the panel.
const Side = tiwi(Pressable)`
  absolute
  flex
  items-center
  justify-center
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12
  enter-fade
  exit-fade
  blur-fade
  duration-300
  ease-out
`;

const PanelPlace = tiwi.view`
  absolute
`;

//
// Component.
//

export const NowPlayingNotch: FC<NowPlayingNotchProps> = props => {
  const { state, track, elapsed, isOpen, screenWidth, notchWidth, hasOutline, isAnimated, rate, still, testID, onToggle, onPrevious, onPlayPause, onNext } = props;
  const isPlaying = state === "playing";
  const isShown = state !== "none";
  const mid = screenWidth / 2;
  const label = isPlaying ? S.playing(track.title, track.artist) : S.paused(track.title, track.artist);
  const sideW = GAP + Math.max(ART, LEVEL_W) + 8;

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
  const isShowingTitle = isShown && !isOpen && (still ? still.isShowingTitle : isShowing);

  const wide = notchWidth + 2 * sideW + WIDEN;
  const drop = isShowingTitle ? { w: wide, h: BAR + DROP } : { w: notchWidth, h: BAR };

  return (
    <Layer role="none" testID={testID}>
      {isShowingTitle ? (
        <>
          <BarFillet side="start" x={mid - drop.w / 2 - BAR_FILLET} y={BAR} />
          <BarFillet side="end" x={mid + drop.w / 2} y={BAR} />
        </>
      ) : null}
      <Drop role="none" style={{ abs: [mid - drop.w / 2, 0], w: drop.w, h: drop.h }}>
        {isShowingTitle ? (
          <DropTitle role="none" style={{ abs: [24, BAR + 4], w: wide - 48, h: DROP - 12 }}>
            <NowPlayingTitle track={track} lines="two" maxWidth={wide - 48} change={still?.change} />
          </DropTitle>
        ) : null}
      </Drop>
      {isShown ? (
        <>
          <Side label={label} popup="dialog" isOpen={isOpen} testID={`${testID}-art`} style={{ abs: [mid - notchWidth / 2 - sideW, 2], w: sideW - GAP + 8, h: BAR - 4 }} onPress={onToggle}>
            <NowPlayingArtwork track={track} size={ART} flip={still?.change} />
          </Side>
          <Side label={label} popup="dialog" isOpen={isOpen} testID={`${testID}-level`} style={{ abs: [mid + notchWidth / 2 + GAP - 8, 2], w: sideW - GAP + 8, h: BAR - 4 }} onPress={onToggle}>
            <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={BANDS} height={LEVEL_H} rate={rate} />
          </Side>
        </>
      ) : null}
      {hasOutline ? <Outline role="none" style={{ abs: [mid - notchWidth / 2, -1], w: notchWidth, h: BAR + 1 }} /> : null}
      {isOpen && isShown ? (
        <>
          <BarFillet side="start" x={mid - NOW_PLAYING_PANEL_W / 2 - BAR_FILLET} y={BAR} />
          <BarFillet side="end" x={mid + NOW_PLAYING_PANEL_W / 2} y={BAR} />
          <PanelPlace role="none" style={{ abs: [mid - NOW_PLAYING_PANEL_W / 2, BAR] }}>
            <NowPlayingPanel track={track} isPlaying={isPlaying} elapsed={elapsed} shape="joined" testID={`${testID}-panel`} onPrevious={onPrevious} onPlayPause={onPlayPause} onNext={onNext} />
          </PanelPlace>
        </>
      ) : null}
    </Layer>
  );
};
