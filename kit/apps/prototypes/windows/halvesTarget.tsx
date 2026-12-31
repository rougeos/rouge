// The place a window will take (T2905): a tinted shape with a line round it, which appears from 96%
// about the screen's edge and leaves the same way (Appear).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Rect, Side } from "./halves-geometry.ts";

//
// Props.
//

interface HalvesTargetProps {
  readonly side: Side;
  readonly rect: Rect;
  readonly spring: [number, number] | undefined;
}

//
// Style.
//

const Shape = tiwi.view`
  absolute
  rounded-window
  corner-continuous
  bg-accent/20
  border-2
  border-accent/70
  enter-standard
  exit-standard
`;

//
// Component.
//

export const HalvesTarget: FC<HalvesTargetProps> = props => {
  const { side, rect: [x, y, w, h], spring } = props;
  return (
    <Shape role="none" testID={`halves-target-${side}`} inert spring={spring} style={{ abs: [x, y], w, h, transformOrigin: side === "left" ? "left" : "right" }} />
  );
};
