// The system change overlay as a black pill that comes out of the black menu bar like a liquid
// (T226), on the desktop whose bar is black and whose desktop is a rounded area under it (T133).
// The pill and the bar are one material: the framework's `liquid` scene draws them as one surface
// on the GPU, joined by a neck that thins and breaks as the pill comes down, and joined again as
// it goes back (docs/scenes.md). The content (the icon and the level, white) is not inside that
// surface: it sits at the pill's resting place, appears with a short fade when the neck breaks and
// fades before the pill goes back, so it never swims in a stretching shape.
//
// Without motion (reduced motion, no GPU) it is a plain black pill in its place. As T194's
// overlay, it is a status named with the whole change, never takes the focus or a press, and
// nothing in it changes on hover. Placed at the top of a screen `screenWidth` wide, its top at the
// bar's top.
import { useEffect, useRef, useState, type FC } from "react";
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
  /** False: a plain pill in its place, no motion (reduced motion, no GPU). */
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

const Pill = tiwi(Row)`
  absolute
  items-center
  gap-3
  ps-3.5
  pe-4.5
  text-white
  rounded-full

  ${{
    plain: `bg-black`,
  }}
`;

// The content fades in and out on its own (the pill's motion is the scene's).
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
      const t = setTimeout(() => setContentShown(true), motion.separate * motion.duration * 1000);
      return () => clearTimeout(t);
    }
    setContentShown(false);
    setStage(s => (s === "gone" || !hasMotion ? "gone" : "back"));
    const t = setTimeout(() => setStage("gone"), motion.backDuration * 1000);
    return () => clearTimeout(t);
  }, [isShown, isHeld, hasMotion, motion.separate, motion.duration, motion.backDuration]);

  // Gone, the scene stays mounted and draws nothing: a window on a software renderer moves to
  // the GPU when a scene first appears, and its first frame then draws without the scene. Kept
  // mounted, that happens before the first change, not on it.
  const isGone = hold === undefined && stage === "gone";
  if (isGone && !hasMotion) return null;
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
          <SceneView name="liquid" params={liquidParams(motion, !isGoingBack, hold?.at)} />
        </Shape>
      ) : null}
      {isGone ? null : (
        <Pill
          role="status"
          aria-label={announcement}
          focusable={false}
          testID={testID}
          $plain={!hasMotion}
          style={{ abs: [(screenWidth - motion.width) / 2, LIQUID_BAR + motion.gap], w: motion.width, h: motion.height }}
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
      )}
    </Layout>
  );
};
