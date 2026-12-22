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
// never the focus, and nothing in it changes on hover. Reduced motion is a known limit (README).
//
// What it draws lies inside what the surface declares (overlay.ts, `barDrawnAreas`; T573), the
// pill at its start, at rest and at its spring's overshoot: a debug check says so when it does
// not, before a user sees the pill cut.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade } from "@rouge-kit/components";
import { OverlayContent } from "./overlayContent.tsx";
import { BAR_HEIGHT } from "./topBar.tsx";
import { useBarCenter } from "./useBarCenter.ts";
import { barDrawnAreas, OVERLAY_BLUR, OVERLAY_GROW, OVERLAY_PILL, OVERLAY_START_MS, overlayContentKey } from "./overlay.ts";

//
// Types.
//

/** Where the pill is: just added at its start, grown (or growing), going back, or gone. */
type Stage = "start" | "out" | "back" | "gone";

//
// Constants.
//

/** Where the pill rests, and where it grows from: half its size in the middle of the bar. In the
 *  points of the pill's column, as wide as the pill and centered on the screen, on a whole point
 *  (a screen of an odd width in points would put it on a half point, and blur its edges). */
const TO = { x: 0, y: BAR_HEIGHT + OVERLAY_PILL.gap, w: OVERLAY_PILL.w, h: OVERLAY_PILL.h };
const FROM = { x: OVERLAY_PILL.w / 4, y: (BAR_HEIGHT - OVERLAY_PILL.h / 2) / 2, w: OVERLAY_PILL.w / 2, h: OVERLAY_PILL.h / 2 };

/** The spring every move of the pill and its content runs on. */
const SPRING: [number, number] = [OVERLAY_GROW.duration / 1000, OVERLAY_GROW.bounce];

//
// Props.
//

interface BarCenterProps {
  /** The screen's width in points, once read (menuBar.tsx): the pill is centered on it. */
  readonly screenWidth: number | undefined;
  /** The pill is about to come out: the screen's width is read again. */
  readonly onOverlayShow: () => void;
}

//
// Style.
//

// Across the top of the surface, the pill's column in its middle: centered by the layout until the
// layer's width is read, then placed on the whole point nearest to that.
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

export const BarCenter: FC<BarCenterProps> = props => {
  const { screenWidth, onOverlayShow } = props;
  const { change, isOverlayShown } = useBarCenter();
  const [stage, setStage] = useState<Stage>(isOverlayShown ? "out" : "gone");
  const [isContentShown, setContentShown] = useState(isOverlayShown);
  const stageRef = useRef(stage);
  stageRef.current = stage;
  // The pill's whole point, from the screen's width.
  const left = screenWidth === undefined ? undefined : Math.round((screenWidth - TO.w) / 2);

  // The screen's width again as the pill comes out: the screen may have changed.
  useEffect(() => {
    if (isOverlayShown) {
      onOverlayShow();
    }
  }, [isOverlayShown]);

  // Debug: the pill at its start, at rest and past it by its spring's bounce (more than a spring
  // of that bounce overshoots), inside one of the areas the surface declares.
  useEffect(() => {
    if (process.env.NODE_ENV === "production" || screenWidth === undefined || left === undefined) {
      return;
    }
    const areas = barDrawnAreas(screenWidth);
    for (const p of [0, 1, 1 + OVERLAY_GROW.bounce]) {
      const at = (a: number, b: number) => a + (b - a) * p;
      const box = { x: left + at(FROM.x, TO.x), y: at(FROM.y, TO.y), w: at(FROM.w, TO.w), h: at(FROM.h, TO.h) };
      const inside = areas.some(a => box.x >= a.x && box.y >= a.y && box.x + box.w <= a.x + a.width && box.y + box.h <= a.y + a.height);
      if (!inside) {
        console.error(`menu bar: the pill at ${p} of its growth (${JSON.stringify(box)}) is outside what the surface declares it draws (overlay.ts, CENTER_MOST): it is cut`);
      }
    }
  }, [screenWidth, left]);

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

  const isDrawn = stage !== "gone" && change !== undefined;
  const p = stage === "out" ? 1 : 0;
  const mix = (a: number, b: number) => a + (b - a) * p;
  const shown = isContentShown ? 1 : 0;

  return (
    <Layer role="none">
      {isDrawn ? (
        <Column role="none" style={left === undefined ? { w: TO.w } : { abs: [left, 0], w: TO.w }}>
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
      ) : null}
    </Layer>
  );
};
