// The blur of the desktop under the window that opens and closes (T1116). On the desktop the
// compositor blurs what is behind a window and draws the window over it; here the window's own
// material would lose its blur while it fades or tilts, as the renderer draws such a window in a
// layer of its own, which has nothing behind it to blur (T182). So the blur is an element under the
// window, outside that layer. It moves with the window on the renderer's springs (its parents'), and
// the page tells it the rest at each step: how much of the window is there, as the strength of the
// blur, and how the tilt or the stretch has shortened it.
import { useSyncExternalStore, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { MATERIAL_RECIPE } from "../materials/material.ts";
import { GEOMETRY } from "./layout.ts";
import { REST, edges, type Pose } from "./motion.ts";

//
// State.
//

let pose: Pose = REST;
const listeners = new Set<() => void>();
const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
};

/** Not the page's state: it changes some 120 times a second, and the page has a whole desktop. */
export function setGlassPose(next: Pose) {
  pose = next;
  listeners.forEach(listener => listener());
}

//
// Props.
//

interface WindowGlassProps {
  readonly perspective: number;
}

//
// Style.
//

const Glass = tiwi.view`
  absolute
  rounded-window
  corner-continuous
`;

//
// Component.
//

export const WindowGlass: FC<WindowGlassProps> = props => {
  const { perspective } = props;
  const { opacity, ...shape } = useSyncExternalStore(subscribe, () => pose);
  if (opacity <= 0) {
    return null;
  }
  // The travel and the zoom are the parents'. A tilted window is a little narrower at its far edge:
  // the blur is as wide as that edge, so that it never shows beside the window.
  const { top, bottom } = edges({ ...shape, opacity, dx: 0, dy: 0, scale: 1 }, GEOMETRY, perspective);
  const w = Math.min(top.w, bottom.w);
  const { radius, saturation } = MATERIAL_RECIPE;
  return (
    <Glass
      role="none"
      testID="wa-glass"
      style={{ abs: [(GEOMETRY.w - w) / 2, top.y], w, h: GEOMETRY.h + bottom.y - top.y, bblur: radius * opacity, bsat: 1 + (saturation - 1) * opacity }}
    />
  );
};
