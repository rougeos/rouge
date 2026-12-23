// The now-playing panel grown out of the item in the bar (T555, step 3; the prototype's
// NowPlayingGrowth and NowPlayingExpanded, T313; the owner, 2026-12-21: "let's give the impression
// that it's the element in the menu bar that zooms and grows and becomes the pill [...] More like
// the Apple dynamic island."). A black shape with continuous corners starts as a pill around the
// item, inside the bar (black on black, so it is not seen), is drawn there a moment, and grows to
// the panel's place 8 pt under the bar on the now-playing spring; the panel is in it, clipped by
// it, growing from the item's width, and fades in with a blur half over the item's fade (the owner:
// "a little more of a crossfade, but with not full cross timing. Maybe like 50% overlap"). Let go,
// it shrinks back into the item the other way round, its content fading first. While it is out it
// takes the pointer (the bar's surface takes it by regions); gone, it takes nothing.
import { useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { NOW_PLAYING_BLUR, NOW_PLAYING_GROW, NOW_PLAYING_SPRING, NOW_PLAYING_START_MS, type NowPlayingBox } from "./nowPlaying.ts";

//
// Types.
//

/** Where the shape is: just added at its start, grown (or growing), shrinking, or gone. */
type Stage = "start" | "out" | "back" | "gone";

//
// Props.
//

interface NowPlayingExpandedProps {
  /** Where the shape grows from and shrinks back to: a pill around the item. */
  readonly from: NowPlayingBox;
  /** Where it rests. */
  readonly to: NowPlayingBox;
  /** Shown: it grows out (or stays); not shown: it shrinks back into the item. */
  readonly isShown: boolean;
  readonly testID: string;
  readonly onHoverChange: (isOver: boolean) => void;
  /** The panel. */
  readonly children: ReactNode;
}

//
// Style.
//

// The shape's box and its content's: each moves on the spring (its `spring` prop).
const Mover = tiwi.view``;

const Shape = tiwi.view`
  flex
  items-center
  justify-center
  w-full
  h-full
  overflow-hidden
  bg-black
  rounded-[22px]
  corner-continuous
  corner-smoothing-bar-pill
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
  const { from, to, isShown, testID, onHoverChange, children } = props;
  const [stage, setStage] = useState<Stage>(isShown ? "out" : "gone");
  const [isContentShown, setContentShown] = useState(isShown);
  const stageRef = useRef(stage);
  stageRef.current = stage;

  useEffect(() => {
    if (isShown) {
      // The content comes in after the item has started to fade.
      const content = setTimeout(() => setContentShown(true), NOW_PLAYING_GROW.inAtMs);
      if (stageRef.current !== "gone") {
        setStage("out");
        return () => clearTimeout(content);
      }
      // Drawn once at its start, then grown, so that it grows from there.
      setStage("start");
      const grow = setTimeout(() => setStage("out"), NOW_PLAYING_START_MS);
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
    // A spring settles a little after its time; the shape is black on the bar's black by then.
    const gone = setTimeout(() => setStage("gone"), NOW_PLAYING_GROW.duration * 1.5);
    return () => clearTimeout(gone);
  }, [isShown]);

  if (stage === "gone") {
    return null;
  }
  const p = stage === "out" ? 1 : 0;
  const mix = (a: number, b: number) => a + (b - a) * p;
  const shown = isContentShown ? 1 : 0;

  return (
    <Mover role="none" spring={NOW_PLAYING_SPRING} style={{ abs: [mix(from.x, to.x), mix(from.y, to.y)], w: mix(from.w, to.w), h: mix(from.h, to.h) }}>
      <Shape role="none" takesPointer={stage === "out"} testID={testID} onHoverChange={onHoverChange}>
        <Mover role="none" spring={NOW_PLAYING_SPRING} style={{ w: to.w, h: to.h, scale: mix(from.w / to.w, 1) }}>
          <Fade role="none" style={{ opacity: shown, blur: NOW_PLAYING_BLUR * (1 - shown) }}>
            {children}
          </Fade>
        </Mover>
      </Shape>
    </Mover>
  );
};
