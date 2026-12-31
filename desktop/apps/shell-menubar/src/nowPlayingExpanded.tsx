// The now-playing panel grown out of the item in the bar (T555, step 3; the prototype's
// NowPlayingGrowth and NowPlayingExpanded, T313; the owner, 2026-12-21: "let's give the impression
// that it's the element in the menu bar that zooms and grows and becomes the pill [...] More like
// the Apple dynamic island."). A black shape with continuous corners starts as a pill around the
// item, inside the bar (black on black, so it is not seen), is drawn there a moment, and grows to
// the panel's place 8 pt under the bar on the now-playing spring; the panel is in it, clipped by
// it, growing from the item's width, and fades in with a blur half over the item's fade (the owner:
// "a little more of a crossfade, but with not full cross timing. Maybe like 50% overlap"). Let go,
// it shrinks back into the item the other way round, its content fading first.
//
// A system change while it is out takes its place (the owner, 2026-12-23: "The volume overlay should
// replace the now playing overlay. The now playing overlay can be shown again afterwards if the
// pointer is still hovering the bar."): the same shape, where it is, takes the overlay's pill's size
// on the same spring, the panel fading out with its blur and the change fading in half over it. So
// there is one shape under the bar at any moment, and it turns from one into the other. Afterwards
// it is the panel again, the same way, or goes back into the middle of the bar as the pill does.
//
// While the panel is out, or a change is in its place with the pointer still there, its whole place
// takes the pointer (the bar's surface takes it by regions), so that the pointer staying is known;
// otherwise it takes nothing.
import { useContext, useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { BarEdge, PillRoundContext } from "./barEdge.tsx";
import { NOW_PLAYING_BLUR, NOW_PLAYING_GROW, NOW_PLAYING_PANEL, NOW_PLAYING_SPRING, NOW_PLAYING_START_MS, type NowPlayingBox } from "./nowPlaying.ts";

//
// Types.
//

/** Where the shape is: just added at its start, grown (or growing), shrinking, or gone. */
type Stage = "start" | "out" | "back" | "gone";

/** What the shape is: the panel, or a system change in its place. */
type Face = "panel" | "overlay";

//
// Props.
//

interface NowPlayingExpandedProps {
  /** Where the shape grows from and shrinks back to: a pill around the item. */
  readonly from: NowPlayingBox;
  /** Where it rests. */
  readonly to: NowPlayingBox;
  /** Where the overlay's pill rests, and where it goes back to in the bar. */
  readonly overlayRest: NowPlayingBox;
  readonly overlayStart: NowPlayingBox;
  /** The panel is asked for: the shape grows out (or stays); else it goes back. */
  readonly isShown: boolean;
  /** A system change, in the panel's place; undefined with none. */
  readonly overlay: ReactNode | undefined;
  readonly testID: string;
  readonly onHoverChange: (isOver: boolean) => void;
  /** The panel. */
  readonly children: ReactNode;
}

//
// Style.
//

// The panel's place, at rest: what takes the pointer.
const Hold = tiwi.view`
  absolute
`;

// The shape's box and its content's: each moves on the spring (its `spring` prop).
const Mover = tiwi.view`
  shrink-0
`;

// Its corners are the panel's; on the pill, lower than twice that, they are its round ends.
const Shape = tiwi.view`
  relative
  w-full
  h-full
  overflow-hidden
  bg-black
  rounded-[22px]
  corner-continuous
  corner-smoothing-bar-pill
`;

const Middle = tiwi.view`
  absolute
  inset-0
  flex
  items-center
  justify-center
`;

// The content's fade, with its blur: 0.2 s both ways.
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

export const NowPlayingExpanded: FC<NowPlayingExpandedProps> = props => {
  const { from, to, overlayRest, overlayStart, isShown, overlay, testID, onHoverChange, children } = props;
  const wanted: Face | undefined = overlay !== undefined ? "overlay" : isShown ? "panel" : undefined;
  const isOut = wanted !== undefined;
  const [stage, setStage] = useState<Stage>(isOut ? "out" : "gone");
  // Whose content is in, and the one that is fading out before it goes.
  const [shown, setShown] = useState<Face | undefined>(wanted);
  const [leaving, setLeaving] = useState<Face | undefined>(undefined);
  const stageRef = useRef(stage);
  stageRef.current = stage;
  // The edge comes once the shape has started to grow, as the content does, and stays while one
  // content takes another's place; it goes at once when the shape goes back.
  const { slow } = useContext(PillRoundContext);
  const spring: [number, number] = [NOW_PLAYING_SPRING[0] * slow, NOW_PLAYING_SPRING[1]];
  const [isRimShown, setRimShown] = useState(isOut);
  useEffect(() => {
    if (!isOut) {
      setRimShown(false);
      return undefined;
    }
    const come = setTimeout(() => setRimShown(true), NOW_PLAYING_GROW.inAtMs * slow);
    return () => clearTimeout(come);
  }, [isOut]);
  // What the shape is, kept while it goes back; and the last change, kept while it fades.
  const face = useRef<Face>(wanted ?? "panel");
  face.current = wanted ?? face.current;
  const lastOverlay = useRef(overlay);
  lastOverlay.current = overlay ?? lastOverlay.current;

  useEffect(() => {
    if (isOut) {
      if (stageRef.current !== "gone") {
        setStage("out");
        return undefined;
      }
      // Drawn once at its start, then grown, so that it grows from there.
      setStage("start");
      const grow = setTimeout(() => setStage("out"), NOW_PLAYING_START_MS * slow);
      return () => clearTimeout(grow);
    }
    if (stageRef.current === "gone") {
      return undefined;
    }
    setStage("back");
    // A spring settles a little after its time; the shape is black on the bar's black by then.
    const gone = setTimeout(() => setStage("gone"), NOW_PLAYING_GROW.duration * 1.5 * slow);
    return () => clearTimeout(gone);
  }, [isOut]);

  // One content goes at once, the other comes half over it.
  const isFirst = useRef(true);
  useEffect(() => {
    if (isFirst.current) {
      isFirst.current = false;
      if (shown === wanted) {
        return undefined;
      }
    }
    setLeaving(shown);
    setShown(undefined);
    const gone = setTimeout(() => setLeaving(undefined), (NOW_PLAYING_GROW.fadeMs + NOW_PLAYING_START_MS) * slow);
    const come = setTimeout(() => setShown(wanted), NOW_PLAYING_GROW.inAtMs * slow);
    return () => {
      clearTimeout(gone);
      clearTimeout(come);
    };
  }, [wanted]);

  if (stage === "gone") {
    return null;
  }
  const isPill = face.current === "overlay";
  const box = stage === "out" ? (isPill ? overlayRest : to) : isPill ? overlayStart : from;
  // Each content's box is there as long as the shape is, as wide as the shape at every moment, so
  // that the one that comes grows or shrinks with it; a content that has gone is not in its box,
  // where it could be pressed.
  const isDrawn = (f: Face) => face.current === f || shown === f || leaving === f;
  const content = (f: Face, size: NowPlayingBox, node: ReactNode) => (
    <Middle role="none">
      <Mover role="none" spring={spring} style={{ w: size.w, h: size.h, scale: box.w / size.w }}>
        <Fade role="none" spring={slow > 1 ? [0.2 * slow, 0] : undefined} style={{ opacity: shown === f ? 1 : 0, blur: shown === f ? 0 : NOW_PLAYING_BLUR }}>
          {isDrawn(f) ? node : null}
        </Fade>
      </Mover>
    </Middle>
  );

  return (
    <Hold
      role="none"
      takesPointer={isShown && stage === "out"}
      style={{ abs: [to.x, to.y], w: to.w, h: to.h }}
      onHoverChange={isOver => onHoverChange(isOver && isShown)}
    >
      <Mover role="none" spring={spring} style={{ abs: [box.x - to.x, box.y - to.y], w: box.w, h: box.h }}>
        <Shape role="none" testID={testID}>
          {content("panel", to, children)}
          {content("overlay", overlayRest, lastOverlay.current)}
        </Shape>
      </Mover>
      <BarEdge box={{ x: box.x - to.x, y: box.y - to.y, w: box.w, h: box.h }} line={-NOW_PLAYING_PANEL.gap} spring={spring} isShown={isRimShown} isPill={false} testID={`${testID}-edge`} />
    </Hold>
  );
};
