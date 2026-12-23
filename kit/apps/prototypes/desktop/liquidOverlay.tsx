// The system change overlay as a black pill that comes out of the black menu bar like a liquid
// (T226), on the desktop whose bar is black and whose desktop is a rounded area under it (T133).
// The pill is an ordinary black element with continuous corners and the bar's pill ends
// (corner-smoothing-bar-pill, T347, which the scene's own pill draws too) that holds the content (the icon
// and the level, white) and clips it to its own shape; the framework's `liquid` scene moves it
// (a shared value the scene publishes each frame, which the pill follows with a `bind`) and draws,
// on the GPU, the liquid around it: the neck that joins it to the bar, thins and breaks as it
// comes down, and joins it again as it goes back (docs/scenes.md). So the content travels with
// the pill from the bar to its place and back, and nothing of it shows outside the black: it
// starts to fade in while the pill is still leaving the bar, and is gone before the pill meets
// the bar on the way back.
//
// Without motion (reduced motion, no GPU) it is the same pill in its place. As T194's overlay, it
// is a status named with the whole change, never takes the focus or a press, and nothing in it
// changes on hover. Placed at the top of a screen `screenWidth` wide, its top at the bar's top.
import { useEffect, useId, useRef, useState, type FC } from "react";
import { SceneView } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Icon, Row } from "@rouge-kit/components";
import { LIQUID_BAR, liquidBox, liquidContentOpacity, liquidParams, type LiquidMotion } from "./liquid-motion.ts";

//
// Types.
//

/** Where the overlay is: coming out (or at rest), going back, or gone. */
type Stage = "out" | "back" | "gone";

//
// Props.
//

interface LiquidOverlayProps {
  /** The change in words, for assistive technology ("Volume, 50%"): the status's name. */
  readonly announcement: string;
  readonly icon: IconData;
  /** The value, from 0 to 1; undefined for a change without one. */
  readonly level: number | undefined;
  /** The level is kept but does not apply (the sound muted): drawn faint. */
  readonly isMuted?: boolean;
  /** Shown: it comes out (or stays and updates in place); not shown: it goes back. */
  readonly isShown: boolean;
  readonly motion: LiquidMotion;
  /** False: the pill in its place, no motion (reduced motion, no GPU). */
  readonly hasMotion: boolean;
  /** A moment held still, for looking at: a share of the emergence or of the way back. */
  readonly hold: { readonly at: number; readonly isReturning: boolean } | undefined;
  readonly screenWidth: number;
  readonly testID?: string;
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

// What lies below the bar's edge: the pill and its content never show inside the bar.
const Below = tiwi.view`
  absolute
  overflow-hidden
`;

const Pill = tiwi(Row)`
  absolute
  items-center
  gap-3
  ps-3.5
  pe-4.5
  text-white
  bg-black
  rounded-full
  corner-continuous
  corner-smoothing-bar-pill
  overflow-hidden
`;

// The content fades in and out on its own; it moves with the pill it is in.
const Content = tiwi(Row)`
  items-center
  gap-3
  transition
  duration-100
  ease-out

  ${{
    hidden: `opacity-0`,
  }}
`;

const Track = tiwi.view`
  h-1
  rounded-full
  bg-white/20
`;

const Fill = tiwi.view`
  h-1
  rounded-full

  ${{
    look: {
      on: `bg-white`,
      muted: `bg-white/35`,
    },
  }}
`;

//
// Component.
//

export const LiquidOverlay: FC<LiquidOverlayProps> = props => {
  const { announcement, icon, level, isMuted, isShown, motion, hasMotion, hold, screenWidth, testID } = props;
  const [stage, setStage] = useState<Stage>(isShown ? "out" : "gone");
  // A new emergence is a new scene element, so that its motion starts from inside the bar.
  const [epoch, setEpoch] = useState(0);
  const [isContentShown, setContentShown] = useState(isShown && !hasMotion);
  // Whether it was shown at the last change: only a change from hidden to shown starts a new
  // emergence (the first picture, a held moment and a change of the knobs do not).
  const wasShown = useRef(isShown);
  // The pill's id: the scene's shape, and the name of the value the scene moves it by.
  const uid = useId();
  const pillID = testID ?? `liquid${uid}`;
  const isHeld = hold !== undefined;

  useEffect(() => {
    if (isHeld) return undefined;
    const isNew = isShown && !wasShown.current;
    wasShown.current = isShown;
    if (isShown) {
      setStage("out");
      if (isNew) setEpoch(e => e + 1);
      if (isNew || !hasMotion) setContentShown(!hasMotion);
      if (!hasMotion) return undefined;
      const t = setTimeout(() => setContentShown(true), motion.contentAt * motion.duration * 1000);
      return () => clearTimeout(t);
    }
    setContentShown(false);
    setStage(s => (s === "gone" || !hasMotion ? "gone" : "back"));
    const t = setTimeout(() => setStage("gone"), motion.backDuration * 1000);
    return () => clearTimeout(t);
  }, [isShown, isHeld, hasMotion, motion.contentAt, motion.duration, motion.backDuration]);

  if (hold === undefined && stage === "gone") return null;
  const box = liquidBox(motion, screenWidth);
  const share = level === undefined ? undefined : Math.min(1, Math.max(0, level));
  // The level's track fills the pill less the icon, the gap and the ends' padding (170 of 232).
  const trackW = motion.width - 62;
  const opacity = hold === undefined ? undefined : hasMotion ? liquidContentOpacity(motion, hold.at, hold.isReturning) : 1;
  const isGoingBack = hold === undefined ? stage === "back" : hold.isReturning;

  return (
    <Layout role="none" style={{ abs: [0, 0], w: screenWidth, h: box.h }}>
      {hasMotion ? (
        <Shape key={epoch} role="none" style={{ abs: [box.x, 0], w: box.w, h: box.h }}>
          <SceneView name="liquid" params={liquidParams(motion, !isGoingBack, hold?.at)} shapeOf={pillID} />
        </Shape>
      ) : null}
      <Below role="none" style={{ abs: [0, LIQUID_BAR], w: screenWidth, h: box.h - LIQUID_BAR }}>
        <Pill
          role="status"
          aria-label={announcement}
          focusable={false}
          testID={pillID}
          bind={hasMotion ? [{ p: "y", src: pillID, i: [0, 1], o: [0, 1], extend: true }] : undefined}
          style={{ abs: [(screenWidth - motion.width) / 2, motion.gap], w: motion.width, h: motion.height }}
        >
          <Content role="none" $hidden={hold === undefined && !isContentShown} style={opacity === undefined ? undefined : { opacity }}>
            <Icon icon={icon} size={18} stroke={1.75} />
            {share === undefined ? null : (
              <Track role="none" style={{ w: trackW }}>
                <Fill role="none" $look={isMuted ? "muted" : "on"} style={{ w: share * trackW }} />
              </Track>
            )}
          </Content>
        </Pill>
      </Below>
    </Layout>
  );
};
