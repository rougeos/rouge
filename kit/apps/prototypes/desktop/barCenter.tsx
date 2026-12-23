// The middle of the black bar as one system (T194). The owner, 2026-12-22: "we will need to build
// this as a unified system with the now playing, as they are mutually exclusive", then: "I don't
// want to have the now playing disappear when an overlay appears, and I want to keep the previous
// anmation of overlays starting from 50% width. But expanding now playing should be exclusive with
// the overlay." So the now-playing indicator (in the bar, or around a notch, T313) stays in the
// bar, and under the bar there is one thing at a time: the indicator's panel, or the overlay of a
// system change (BarOverlay, T344's pill grown from half its size); which, and when, is its
// controller's (useBarCenter, the rules). A change while the panel is out shows in the panel's
// lower row, in place of the position (or, the alternative, waits for the panel to go back).
// Drawn over the desktop, its places worked out from the screen's width; it never takes the focus,
// and the overlay takes no press.
import { useEffect, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade } from "@rouge-kit/components";
import { BarOverlay } from "./barOverlay.tsx";
import { NowPlayingIndicator } from "./nowPlayingIndicator.tsx";
import { NowPlayingNotch } from "./nowPlayingNotch.tsx";
import { NOW_PLAYING_PANEL, NOW_PLAYING_POSITION_W } from "./nowPlayingPanel.tsx";
import { NowPlayingPosition } from "./nowPlayingPosition.tsx";
import { OverlayContent } from "./overlayContent.tsx";
import { useBarCenter, type BarCenterHolds } from "./useBarCenter.ts";
import type { NowPlayingHold } from "./nowPlayingGrowth.tsx";
import { NOW_PLAYING_RATE, type NowPlayingState, type NowPlayingTrack } from "./nowPlaying.ts";
import {
  BAR_GROW,
  BAR_PILL,
  BAR_REDUCED_GROW,
  barContentKey,
  type BarWhilePanel,
  type SystemChange,
  type SystemReport,
} from "./bar-center.ts";

//
// Constants.
//

/** The height of the panel's lower row: the position's, which a change takes the place of. */
const FOOTER_H = 12;

/** What the pill holds before the first change: never seen (the pill is gone then), it keeps the
 *  pill drawn from the start, so that the first change grows it out instead of mounting it at rest. */
const NO_CHANGE: SystemChange = { kind: "volume", level: 0, isMuted: false };

//
// Props.
//

interface BarCenterProps {
  readonly playback: NowPlayingState;
  readonly track: NowPlayingTrack;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  /** The latest system change reported, if any. */
  readonly report: SystemReport | undefined;
  readonly screenWidth: number;
  /** The bar's height, in points: 28, or a notch's own where that is more (T606). */
  readonly barHeight: number;
  /** The notch's width on a screen with one; undefined for the bar alone. */
  readonly notchWidth: number | undefined;
  /** Draws the notch's outline (a prototype's aid: a real notch is not seen). */
  readonly hasOutline: boolean;
  readonly whilePanel: BarWhilePanel;
  /** Reduced motion: nothing grows or moves; things fade at their places, with no blur. */
  readonly isReduced: boolean;
  /** The panel held out as if the pointer stayed over it (the entry's switch). */
  readonly isPanelHeld: boolean;
  /** The level moves; off for a picture. */
  readonly isAnimated: boolean;
  /** A picture: a moment of the way out or back held still, and a moment of a cross-fade. */
  readonly still: { readonly hold: NowPlayingHold; readonly crossFrom: { readonly change: SystemChange; readonly at: number } | undefined } | undefined;
  readonly testID: string;
  readonly onHoldsChange: (holds: BarCenterHolds, change: SystemChange | undefined) => void;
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

//
// Component.
//

export const BarCenter: FC<BarCenterProps> = props => {
  const {
    playback,
    track,
    elapsed,
    report,
    screenWidth,
    barHeight,
    notchWidth,
    hasOutline,
    whilePanel,
    isReduced,
    isPanelHeld,
    isAnimated,
    still,
    testID,
    onHoldsChange,
    onPrevious,
    onPlayPause,
    onNext,
  } = props;
  const hasNowPlaying = playback !== "none";
  const [isPanelWanted, setPanelWanted] = useState(false);
  const { holds, change, isOverlayShown, isPanelBlocked, panelChange } = useBarCenter(hasNowPlaying, report, isPanelWanted, whilePanel);
  useEffect(() => onHoldsChange(holds, change), [holds, change]);

  const grow = isReduced ? BAR_REDUCED_GROW : BAR_GROW;

  // The pill at rest, and where it grows from: half its size in the middle of the bar (or of the
  // notch), as accepted (T344); under reduced motion, its place.
  const to = { x: (screenWidth - BAR_PILL.w) / 2, y: barHeight + BAR_PILL.gap, w: BAR_PILL.w, h: BAR_PILL.h };
  const from = { x: (screenWidth - BAR_PILL.w / 2) / 2, y: (barHeight - BAR_PILL.h / 2) / 2, w: BAR_PILL.w / 2, h: BAR_PILL.h / 2 };

  // What the indicator is asked: no panel while the pill is out or going back; the panel held;
  // under its head, the position or a change, cross-faded.
  const center = {
    isPanelBlocked,
    isPanelHeld,
    panelFooter: (
      <CrossFade contentKey={panelChange ? barContentKey(panelChange) : "position"} resize="instant" testID={`${testID}-footer`}>
        {panelChange ? (
          <OverlayContent change={panelChange} place="panel" width={NOW_PLAYING_PANEL.w} height={FOOTER_H} testID={`${testID}-footer-change`} />
        ) : (
          <NowPlayingPosition track={track} elapsed={elapsed} trackWidth={NOW_PLAYING_POSITION_W} width={NOW_PLAYING_PANEL.w} />
        )}
      </CrossFade>
    ),
    onPanelWanted: setPanelWanted,
  };

  return (
    <Layer role="none" testID={testID}>
      {/* Under the indicator: the pill starts in the middle of the bar, under the item. */}
      <BarOverlay
        change={change ?? NO_CHANGE}
        isShown={isOverlayShown}
        from={from}
        to={to}
        grow={grow}
        isReduced={isReduced}
        hold={still && isOverlayShown ? still.hold : undefined}
        crossFrom={still?.crossFrom}
        testID={`${testID}-overlay`}
      />
      {notchWidth === undefined ? (
        <NowPlayingIndicator
          state={playback}
          track={track}
          elapsed={elapsed}
          screenWidth={screenWidth}
          barHeight={barHeight}
          isAnimated={isAnimated}
          rate={NOW_PLAYING_RATE}
          grow={grow}
          hold={isOverlayShown ? undefined : still?.hold}
          center={center}
          testID={`${testID}-now-playing`}
          onPrevious={onPrevious}
          onPlayPause={onPlayPause}
          onNext={onNext}
        />
      ) : (
        <NowPlayingNotch
          state={playback}
          track={track}
          elapsed={elapsed}
          screenWidth={screenWidth}
          barHeight={barHeight}
          notchWidth={notchWidth}
          hasOutline={hasOutline}
          isAnimated={isAnimated}
          rate={NOW_PLAYING_RATE}
          grow={grow}
          still={still ? { isShowingTitle: false, hold: isOverlayShown ? undefined : still.hold } : undefined}
          center={center}
          testID={`${testID}-now-playing`}
          onPrevious={onPrevious}
          onPlayPause={onPlayPause}
          onNext={onNext}
        />
      )}
    </Layer>
  );
};
