// The overlay of a system change in the middle of the black bar, as one system with the now-playing
// indicator (T194). The pill the owner accepted for volume and brightness (T344, 2026-12-21:
// "That's pretty good! Let's go with this for now."), for the six changes: a black pill grown out
// of the bar with the now-playing motion (NowPlayingGrowth, the piece the now-playing panel grows
// with too), 232 by 44 pt and 8 pt under the bar at rest, its content (OverlayContent) inside it
// and clipped by it, fading in with a blur; it goes back the other way, its content fading first.
// Where it grows from is its caller's: from half its size in the middle of the bar when nothing
// plays (T344's start), from the indicator's own box when it takes the indicator's place. Another
// change while it is out changes its content in place: a new level of the same kind moves, another
// kind (or another state, another device) cross-fades with the library's CrossFade ("when going
// from volume to brightness while the pill is open, let's use the standard crossblurfade
// control"); the pill keeps its shape, so there are never two. Under reduced motion it does not
// grow: it fades in and out at its place, with no blur. It never takes the focus or a press, and
// nothing in it changes on hover.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade } from "@rouge-kit/components";
import { NowPlayingFade } from "./nowPlayingFade.tsx";
import { NowPlayingGrowth, type NowPlayingBox, type NowPlayingHold } from "./nowPlayingGrowth.tsx";
import { OverlayContent } from "./overlayContent.tsx";
import { barContentKey, type SystemChange } from "./bar-center.ts";
import type { NowPlayingGrow } from "./nowPlaying.ts";

//
// Props.
//

interface BarOverlayProps {
  readonly change: SystemChange;
  /** Shown: it comes out (or stays and updates in place); not shown: it goes back. */
  readonly isShown: boolean;
  /** Where it grows from, inside the bar, and where it rests. */
  readonly from: NowPlayingBox;
  readonly to: NowPlayingBox;
  readonly grow: NowPlayingGrow;
  /** Reduced motion: it fades at its place instead of growing. */
  readonly isReduced: boolean;
  /** A moment held still, for looking at: a share of the way out or of the way back. */
  readonly hold: NowPlayingHold | undefined;
  /** A moment of a cross-fade held still, for looking at: the change it comes from, and how far
   *  (0 the old content whole, 1 the new one). */
  readonly crossFrom: { readonly change: SystemChange; readonly at: number } | undefined;
  readonly testID: string;
}

//
// Style.
//

// Where the pill is laid out from: the screen's top start, as the indicator's layer.
const Place = tiwi.view`
  absolute
  top-0
  start-0
`;

const Frame = tiwi.view`
  relative
`;

const Layer = tiwi.view`
  flex
`;

//
// Component.
//

export const BarOverlay: FC<BarOverlayProps> = props => {
  const { change, isShown, from, to, grow, isReduced, hold, crossFrom, testID } = props;

  return (
    <Place role="none">
      <NowPlayingFade isMoving={isReduced} shown={!isReduced || isShown || hold !== undefined ? 1 : 0} time={isShown ? grow.opening.in : grow.closing.out} blur={0}>
        <NowPlayingGrowth
          from={isReduced ? to : from}
          to={to}
          grow={grow}
          corners="pill"
          startAnchor={undefined}
          isShown={isShown}
          hold={hold}
          testID={`${testID}-shape`}
          onHoverChange={undefined}
        >
          {crossFrom ? (
            <Frame role="none" style={{ w: to.w, h: to.h }}>
              <Layer role="none" style={{ opacity: crossFrom.at, blur: 4 * (1 - crossFrom.at) }}>
                <OverlayContent change={change} place="pill" width={to.w} height={to.h} testID={testID} />
              </Layer>
              <Layer role="none" style={{ abs: [0, 0], opacity: 1 - crossFrom.at, blur: 4 * crossFrom.at }}>
                <OverlayContent change={crossFrom.change} place="pill" width={to.w} height={to.h} testID={`${testID}-leaving`} />
              </Layer>
            </Frame>
          ) : (
            <CrossFade contentKey={barContentKey(change)} testID={`${testID}-content`}>
              <OverlayContent change={change} place="pill" width={to.w} height={to.h} testID={testID} />
            </CrossFade>
          )}
        </NowPlayingGrowth>
      </NowPlayingFade>
    </Place>
  );
};
