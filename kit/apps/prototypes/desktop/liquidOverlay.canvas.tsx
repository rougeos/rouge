// The system change overlay that comes out of the black menu bar like a liquid (T226): the fixed
// moments of its motion side by side, coming out and going back, then the pill at rest with each
// content and without motion, and its end magnified beside the circular end it had before. The
// overlay exploration itself is gone (the owner, 2026-12-22: "We can remove the other overlay
// explorations."; the settled design is barCenter.canvas.tsx, T194). This entry stays, hidden
// from the canvas's list, as the fixture of the pictures suite's check that the liquid scene's
// pill is the element's at the hand-over (packages/components/test/pill-ends.mjs, T347), until
// the scene's fate is decided (T536). The values are made up.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { sun, volume1, volume2, volumeX } from "@rouge-kit/icons";
import { Column, Row } from "@rouge-kit/components";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { LiquidOverlay } from "./liquidOverlay.tsx";
import { LIQUID_MOTION } from "./liquid-motion.ts";
import { strings } from "./strings.ts";

//
// Types.
//

type Kind = "volume" | "brightness";

/** What the overlay shows: a level on the keys' 16 steps. */
interface Change {
  readonly kind: Kind;
  readonly step: number;
  readonly isMuted: boolean;
}

//
// Constants.
//

const S = strings.overlay;
const GROUP = "Prototypes/Desktop";
const STEPS = 16;

const SCREEN_W = 1440;

/** The moments of the stills, as shares of each motion. */
const MOMENTS = [0, 0.15, 0.3, 0.45, 0.6, 0.75, 1];

const CELL_W = 264;

/** How much the comparison of the pill's ends is magnified. */
const MAGNIFY = 4;

//
// Props.
//

interface StillProps {
  readonly at: number;
  readonly isReturning: boolean;
  readonly change: Change;
  readonly hasMotion: boolean;
  // The pill's id (and the scene's shape), unique in the entry.
  readonly testID: string;
}

//
// Style.
//

const StillsLayout = tiwi(Column)`
  gap-3
`;

const StillsNote = tiwi.text`
  w-[1904px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Strip = tiwi(Row)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const StillBox = tiwi(Column)`
  gap-1
`;

const CellCaption = tiwi.text`
  text-xs
  text-secondary
`;

// A slice of the desktop at the middle of its top: the black bar and, under it, the top of the
// rounded area and its wallpaper (the desktop's own gradient, as it falls there).
const Cell = tiwi.view`
  relative
  w-[264px]
  h-[104px]
  overflow-hidden
  bg-black
`;

const Wallpaper = tiwi.view`
  absolute
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

// A window on the left end of the pill at rest, magnified.
const EndCell = tiwi.view`
  relative
  w-[264px]
  h-[200px]
  overflow-hidden
  bg-white
`;

const ArcEnd = tiwi.view`
  absolute
  bg-black
  rounded-full
`;

const ContinuousEnd = tiwi.view`
  absolute
  bg-black
  rounded-full
  corner-continuous
  corner-smoothing-bar-pill
`;

const ArcLine = tiwi.view`
  absolute
  rounded-full
  border-2
  border-[#e5372b]
`;

const ContinuousLine = tiwi.view`
  absolute
  rounded-full
  corner-continuous
  corner-smoothing-bar-pill
  border-2
  border-black
`;

//
// Component.
//

const percent = (c: Change) => S.percent(c.step / STEPS);
const iconOf = (c: Change): IconData => (c.kind === "brightness" ? sun : c.isMuted || c.step === 0 ? volumeX : c.step <= 6 ? volume1 : volume2);
const said = (c: Change) => (c.kind === "brightness" ? S.brightness(percent(c)) : c.isMuted ? S.volumeMuted : S.volume(percent(c)));

const Still: FC<StillProps> = props => {
  const { at, isReturning, change, hasMotion, testID } = props;

  return (
    <StillBox role="none">
      <Cell role="none">
        <Wallpaper role="none" style={{ abs: [-(SCREEN_W - CELL_W) / 2, DESKTOP_BAR.h], w: SCREEN_W, h: 872 }} />
        <LiquidOverlay
          announcement={said(change)}
          icon={iconOf(change)}
          level={change.step / STEPS}
          isMuted={change.isMuted}
          isShown
          motion={LIQUID_MOTION}
          hasMotion={hasMotion}
          hold={{ at, isReturning }}
          screenWidth={CELL_W}
          testID={testID}
        />
      </Cell>
      <CellCaption>{`${Math.round(at * 100)}%`}</CellCaption>
    </StillBox>
  );
};

const Stills: FC = () => {
  const volume: Change = { kind: "volume", step: 9, isMuted: false };
  const end = { abs: [24, 12] as [number, number], w: LIQUID_MOTION.width * MAGNIFY, h: LIQUID_MOTION.height * MAGNIFY };

  return (
    <StillsLayout>
      <StillsNote>Fixed moments of the motion, as shares of its duration (coming out 0.4 s, the content fading in from 15% and the neck breaking at 60%; going back 0.32 s, the content gone before the pill meets the bar), on a slice of the desktop at the middle of the black bar's lower edge. Then the pill at rest with each content, and without motion (reduced motion, no GPU): the same pill, simply there. Last, the pill's end magnified 4 times: the circular arc it had before, the continuous curve it has now (the one our controls use for a full rounding), and the two outlines over each other.</StillsNote>
      <Caption>Coming out</Caption>
      <Strip>
        {MOMENTS.map(at => <Still key={at} at={at} isReturning={false} change={volume} hasMotion testID={`still-out-${at}`} />)}
      </Strip>
      <Caption>Going back</Caption>
      <Strip>
        {MOMENTS.map(at => <Still key={at} at={at} isReturning change={volume} hasMotion testID={`still-back-${at}`} />)}
      </Strip>
      <Caption>At rest: volume, muted, brightness; then each without motion</Caption>
      <Strip>
        <Still at={1} isReturning={false} change={volume} hasMotion testID="still-rest-volume" />
        <Still at={1} isReturning={false} change={{ kind: "volume", step: 9, isMuted: true }} hasMotion testID="still-rest-muted" />
        <Still at={1} isReturning={false} change={{ kind: "brightness", step: 12, isMuted: false }} hasMotion testID="still-rest-brightness" />
        <Still at={1} isReturning={false} change={volume} hasMotion={false} testID="still-flat-volume" />
        <Still at={1} isReturning={false} change={{ kind: "volume", step: 9, isMuted: true }} hasMotion={false} testID="still-flat-muted" />
        <Still at={1} isReturning={false} change={{ kind: "brightness", step: 12, isMuted: false }} hasMotion={false} testID="still-flat-brightness" />
      </Strip>
      <Caption>{`The pill's end at rest, ${MAGNIFY} times: before (a circular arc), now (continuous curvature), both outlines (the arc in red)`}</Caption>
      <Strip>
        <EndCell role="none">
          <ArcEnd role="none" style={end} />
        </EndCell>
        <EndCell role="none">
          <ContinuousEnd role="none" style={end} />
        </EndCell>
        <EndCell role="none">
          <ArcLine role="none" style={end} />
          <ContinuousLine role="none" style={end} />
        </EndCell>
      </Strip>
    </StillsLayout>
  );
};

export const LiquidOverlayStills = entry("Desktop: overlay from the black bar, the motion in stills (compare)", () => <Stills />,
  { group: GROUP, size: [1952, 820], padding: 24, background: "sunken", hidden: true });
