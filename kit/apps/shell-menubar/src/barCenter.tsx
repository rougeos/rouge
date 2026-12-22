// The middle of the bar (T555): the overlay of a system change, as settled with the owner in the
// Desktop prototype (T194; its BarCenter, BarOverlay and NowPlayingGrowth). A black pill with the
// bar's smoother ends grows out of the bar from half its size in the bar's middle (black on black,
// so its start is not seen) to its place 8 pt under the bar, on the now-playing spring the owner
// settled (overlay.ts), its content (OverlayContent) inside it, clipped by it, scaled with it and
// fading in with a blur once it has started to grow. It goes back the other way, its content
// fading first. Another change while it is out changes its content in place, with the library's
// CrossFade; the pill keeps its shape, so there are never two. When and what is its controller's
// (useBarCenter).
//
// It draws in the part of the bar's surface under the bar, which windows are not kept out of; it
// takes no press there (the surface takes the pointer by regions: only the bar does, topBar.tsx),
// never the focus, and nothing in it changes on hover. Reduced motion is the renderer's: it plays
// the moves at once and keeps a short fade.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade } from "@rouge-kit/components";
import { OverlayContent } from "./overlayContent.tsx";
import { BAR_HEIGHT } from "./topBar.tsx";
import { useBarCenter } from "./useBarCenter.ts";
import { OVERLAY_BLUR, OVERLAY_GROW, OVERLAY_PILL, OVERLAY_START_MS, overlayContentKey } from "./overlay.ts";

//
// Types.
//

/** Where the pill is: just added at its start, grown (or growing), going back, or gone. */
type Stage = "start" | "out" | "back" | "gone";

//
// Constants.
//

/** Where the pill rests, and where it grows from: half its size in the middle of the bar. In the
 *  points of the pill's column, as wide as the pill and centered on the screen. */
const TO = { x: 0, y: BAR_HEIGHT + OVERLAY_PILL.gap, w: OVERLAY_PILL.w, h: OVERLAY_PILL.h };
const FROM = { x: OVERLAY_PILL.w / 4, y: (BAR_HEIGHT - OVERLAY_PILL.h / 2) / 2, w: OVERLAY_PILL.w / 2, h: OVERLAY_PILL.h / 2 };

/** The spring every move of the pill and its content runs on. */
const SPRING: [number, number] = [OVERLAY_GROW.duration / 1000, OVERLAY_GROW.bounce];

//
// Style.
//

// Across the top of the surface, the pill's column in its middle.
const Layer = tiwi.view`
  flex
  flex-col
  absolute
  top-0
  inset-x-0
  items-center
`;

const Column = tiwi.view`
  relative
`;

// The pill's box and its content's: each moves on the spring (its `spring` prop).
const Mover = tiwi.view``;

const Shape = tiwi.view`
  flex
  items-center
  justify-center
  w-full
  h-full
  overflow-hidden
  bg-black
  rounded-full
  corner-continuous
  corner-smoothing-bar-pill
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

export const BarCenter: FC = () => {
  const { change, isOverlayShown } = useBarCenter();
  const [stage, setStage] = useState<Stage>(isOverlayShown ? "out" : "gone");
  const [isContentShown, setContentShown] = useState(isOverlayShown);
  const stageRef = useRef(stage);
  stageRef.current = stage;

  useEffect(() => {
    if (isOverlayShown) {
      // The content comes in once the pill has started to grow.
      const content = setTimeout(() => setContentShown(true), OVERLAY_GROW.contentInAt);
      if (stageRef.current !== "gone") {
        setStage("out");
        return () => clearTimeout(content);
      }
      // Drawn once at its start, then grown, so that it grows from there.
      setStage("start");
      const grow = setTimeout(() => setStage("out"), OVERLAY_START_MS);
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
    // A spring settles a little after its time; the pill is black on the bar's black by then.
    const gone = setTimeout(() => setStage("gone"), OVERLAY_GROW.duration * 1.5);
    return () => clearTimeout(gone);
  }, [isOverlayShown]);

  if (stage === "gone" || change === undefined) {
    return null;
  }
  const p = stage === "out" ? 1 : 0;
  const mix = (a: number, b: number) => a + (b - a) * p;
  const shown = isContentShown ? 1 : 0;

  return (
    <Layer role="none">
      <Column role="none" style={{ w: TO.w }}>
        <Mover role="none" spring={SPRING} style={{ abs: [mix(FROM.x, TO.x), mix(FROM.y, TO.y)], w: mix(FROM.w, TO.w), h: mix(FROM.h, TO.h) }}>
          <Shape role="none" testID="bar-overlay">
            <Mover role="none" spring={SPRING} style={{ w: TO.w, h: TO.h, scale: mix(FROM.w / TO.w, 1) }}>
              <Fade role="none" style={{ opacity: shown, blur: OVERLAY_BLUR * (1 - shown) }}>
                <CrossFade contentKey={overlayContentKey(change)} testID="bar-overlay-content">
                  <OverlayContent change={change} width={TO.w} height={TO.h} testID="bar-overlay-change" />
                </CrossFade>
              </Fade>
            </Mover>
          </Shape>
        </Mover>
      </Column>
    </Layer>
  );
};
