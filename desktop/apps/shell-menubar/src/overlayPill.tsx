// The pill that shows a system change, as settled with the owner in the Desktop prototype (T194; its
// BarOverlay and NowPlayingGrowth). It grows from `from` to `to`, on the now-playing spring the owner
// settled (overlay.ts), its content (OverlayContent) inside it, clipped by it, scaled with it and
// fading in with a blur once it has started to grow. It goes back the other way, its content fading
// first. Another change while it is out changes its content in place, with the library's CrossFade; the
// pill keeps its shape, so there are never two.
//
// The bar's middle draws it (BarCenter), and the locked screen, which is a program of its own
// (desktop/apps/lock, T2219). So nothing of the bar is imported here.
import { useContext, useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade } from "@rouge-kit/components";
import { BarPill, PillRoundContext } from "./barPill.tsx";
import { OverlayContent } from "./overlayContent.tsx";
import { OVERLAY_BLUR, OVERLAY_GROW, OVERLAY_START_MS, overlayContentKey, type OverlayBox, type SystemChange } from "./overlay.ts";

//
// Types.
//

/** Where the pill is: just added at its start, grown (or growing), going back, or gone. */
type Stage = "start" | "out" | "back" | "gone";

//
// Constants.
//

/** The spring every move of the pill and its content runs on. */
const SPRING: [number, number] = [OVERLAY_GROW.duration / 1000, OVERLAY_GROW.bounce];

//
// Props.
//

interface OverlayPillProps {
  /** The change it shows, or showed last. */
  readonly change: SystemChange | undefined;
  readonly isShown: boolean;
  /** Where it grows from and goes back to, and where it rests: in its parent. */
  readonly from: OverlayBox;
  readonly to: OverlayBox;
  readonly testID: string;
}

//
// Style.
//

// The pill's box and its content's: each moves on the spring (its `spring` prop).
const Mover = tiwi.view``;

const Shape = tiwi(BarPill)`
  flex
  items-center
  justify-center
  w-full
  h-full
  rounded-full
`;

// The content's fade, with its blur: 0.2 s both ways (OVERLAY_GROW).
const Fade = tiwi.view`
  flex
  items-center
  justify-center
  transition
  ease-out
  duration-200
`;

//
// Component.
//

export const OverlayPill: FC<OverlayPillProps> = props => {
  const { change, isShown, from, to, testID } = props;
  const [stage, setStage] = useState<Stage>(isShown ? "out" : "gone");
  const [isContentShown, setContentShown] = useState(isShown);
  const { rim, slow } = useContext(PillRoundContext);
  const spring: [number, number] = [SPRING[0] * slow, SPRING[1]];
  const stageRef = useRef(stage);
  stageRef.current = stage;

  useEffect(() => {
    if (isShown) {
      // The content comes in once the pill has started to grow.
      const content = setTimeout(() => setContentShown(true), OVERLAY_GROW.contentInAt * slow);
      if (stageRef.current !== "gone") {
        setStage("out");
        return () => clearTimeout(content);
      }
      // Drawn once at its start, then grown, so that it grows from there.
      setStage("start");
      const grow = setTimeout(() => setStage("out"), OVERLAY_START_MS * slow);
      return () => {
        clearTimeout(grow);
        clearTimeout(content);
      };
    }
    setContentShown(false);
    if (stageRef.current === "gone") {
      return undefined;
    }
    setStage("back");
    // A spring settles a little after its time; the pill is out of sight by then.
    const gone = setTimeout(() => setStage("gone"), OVERLAY_GROW.duration * 1.5 * slow);
    return () => clearTimeout(gone);
  }, [isShown]);

  if (stage === "gone" || change === undefined) {
    return undefined;
  }

  const p = stage === "out" ? 1 : 0;
  const mix = (a: number, b: number) => a + (b - a) * p;
  const shown = isContentShown ? 1 : 0;

  return (
    <Mover role="none" spring={spring} style={{ abs: [mix(from.x, to.x), mix(from.y, to.y)], w: mix(from.w, to.w), h: mix(from.h, to.h) }}>
      <Shape role="none" testID={testID} spring={spring} $edge={`${rim}-${isContentShown ? "in" : "out"}`}>
        <Mover role="none" spring={spring} style={{ w: to.w, h: to.h, scale: mix(from.w / to.w, 1) }}>
          <Fade role="none" spring={slow > 1 ? [0.2 * slow, 0] : undefined} style={{ opacity: shown, blur: OVERLAY_BLUR * (1 - shown) }}>
            <CrossFade contentKey={overlayContentKey(change)} testID={`${testID}-content`}>
              <OverlayContent change={change} testID={`${testID}-change`} />
            </CrossFade>
          </Fade>
        </Mover>
      </Shape>
    </Mover>
  );
};
