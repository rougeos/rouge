// The now-playing panel, out of the black bar (T313): the overlays' liquid motion (T226, the
// framework's `liquid` scene; the owner, 2026-12-21: "re-use the liquid animation from the
// overlays"). A black shape with continuous corners swells out of the bar under the middle,
// necks, pinches off and settles 8 pt under it, and goes back into the bar when it is let go. It
// holds the panel (NowPlayingPanel), which travels with it, clipped by it: the panel fades in with
// a blur while the shape is still leaving the bar, and out at once on the way back, so it is gone
// before the shape meets the bar. A picture can hold a moment of either way.
import { useEffect, useId, useRef, useState, type FC } from "react";
import { SceneView } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { LIQUID_BAR, LIQUID_MOTION, liquidBox, liquidContentOpacity, liquidParams, type LiquidMotion } from "./liquid-motion.ts";
import { NOW_PLAYING_PANEL, NowPlayingPanel } from "./nowPlayingPanel.tsx";
import type { NowPlayingTrack } from "./nowPlaying.ts";

//
// Types.
//

/** Where the shape is: coming out (or at rest), going back, or gone. */
type Stage = "out" | "back" | "gone";

//
// Constants.
//

/** The overlay's motion, at the panel's size. */
const MOTION: LiquidMotion = { ...LIQUID_MOTION, width: NOW_PLAYING_PANEL.w, height: NOW_PLAYING_PANEL.h };

/** How far the panel's content blurs as it comes and goes, in points. */
const BLUR = 6;

//
// Props.
//

interface NowPlayingExpandedProps {
  readonly track: NowPlayingTrack;
  readonly isPlaying: boolean;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  /** Shown: it comes out (or stays); not shown: it goes back into the bar. */
  readonly isShown: boolean;
  /** A moment held still, for a picture: a share of the way out or of the way back. */
  readonly hold: { readonly at: number; readonly isReturning: boolean } | undefined;
  readonly screenWidth: number;
  readonly testID: string;
  readonly onHoverChange: (isOver: boolean) => void;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
}

//
// Style.
//

const Layout = tiwi.view`
  absolute
`;

const Shape = tiwi.view`
  absolute
`;

// What lies below the bar's edge: the shape and the panel never show inside the bar.
const Below = tiwi.view`
  absolute
  overflow-hidden
`;

const Pill = tiwi.view`
  absolute
  bg-black
  rounded-[22px]
  corner-continuous
  overflow-hidden
`;

const Content = tiwi.view`
  enter-fade
  exit-fade
  blur-fade
  duration-150
  ease-out
`;

//
// Component.
//

export const NowPlayingExpanded: FC<NowPlayingExpandedProps> = props => {
  const { track, isPlaying, elapsed, isShown, hold, screenWidth, testID, onHoverChange, onPrevious, onPlayPause, onNext } = props;
  const [stage, setStage] = useState<Stage>(isShown ? "out" : "gone");
  // A new way out is a new scene element, so that its motion starts from inside the bar.
  const [epoch, setEpoch] = useState(0);
  const [isContentShown, setContentShown] = useState(false);
  const wasShown = useRef(isShown);
  const uid = useId();
  const pillID = `${testID}${uid}`;
  const isHeld = hold !== undefined;

  useEffect(() => {
    if (isHeld) return undefined;
    const isNew = isShown && !wasShown.current;
    wasShown.current = isShown;
    if (isShown) {
      setStage("out");
      if (isNew) {
        setEpoch(e => e + 1);
        setContentShown(false);
      }
      const t = setTimeout(() => setContentShown(true), MOTION.contentAt * MOTION.duration * 1000);
      return () => clearTimeout(t);
    }
    setContentShown(false);
    setStage(s => (s === "gone" ? "gone" : "back"));
    const t = setTimeout(() => setStage("gone"), MOTION.backDuration * 1000);
    return () => clearTimeout(t);
  }, [isShown, isHeld]);

  if (!isHeld && stage === "gone") return null;
  const box = liquidBox(MOTION, screenWidth);
  const isGoingBack = isHeld ? hold.isReturning : stage === "back";
  const opacity = isHeld ? liquidContentOpacity(MOTION, hold.at, hold.isReturning) : undefined;
  const panel = (
    <NowPlayingPanel track={track} isPlaying={isPlaying} elapsed={elapsed} testID={`${testID}-panel`} onPrevious={onPrevious} onPlayPause={onPlayPause} onNext={onNext} />
  );

  return (
    <Layout role="none" style={{ abs: [0, 0], w: screenWidth, h: box.h }}>
      <Shape key={epoch} role="none" style={{ abs: [box.x, 0], w: box.w, h: box.h }}>
        <SceneView name="liquid" params={liquidParams(MOTION, !isGoingBack, hold?.at)} shapeOf={pillID} />
      </Shape>
      <Below role="none" style={{ abs: [0, LIQUID_BAR], w: screenWidth, h: box.h - LIQUID_BAR }}>
        <Pill
          role="none"
          testID={pillID}
          bind={[{ p: "y", src: pillID, i: [0, 1], o: [0, 1], extend: true }]}
          style={{ abs: [(screenWidth - MOTION.width) / 2, MOTION.gap], w: MOTION.width, h: MOTION.height }}
          onHoverChange={onHoverChange}
        >
          {opacity !== undefined ? (
            <Content role="none" style={{ opacity, blur: BLUR * (1 - opacity) }}>{panel}</Content>
          ) : isContentShown ? (
            <Content role="none">{panel}</Content>
          ) : null}
        </Pill>
      </Below>
    </Layout>
  );
};
