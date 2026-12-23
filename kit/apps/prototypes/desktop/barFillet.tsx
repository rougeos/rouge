// The inside curve where a black shape that hangs from the black bar meets the bar's lower edge
// (T313): a quarter of black between the shape's side and the bar, so the two read as one shape
// and not as a box stuck under a bar. Drawn as the outside of a circle in a square box: a black
// ring around a hole of the fillet's radius, clipped to the box. A circle, not yet a continuous
// curve: the liquid scene draws the continuous one (T226); this is the prototype's stand-in.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

/** The fillet's radius, in points. */
export const BAR_FILLET = 10;

//
// Props.
//

interface BarFilletProps {
  /** Which side of the hanging shape it is on: before it (its curve opens to the start) or after. */
  readonly side: "start" | "end";
  /** Where its box's top-left corner is, in the parent's points. */
  readonly x: number;
  readonly y: number;
  /** Shown while the shape hangs below the bar; it fades out as the shape goes back into it. */
  readonly isShown: boolean;
}

//
// Style.
//

// It moves with the shape it belongs to, on the same spring.
const Box = tiwi.view`
  absolute
  overflow-hidden
  transition
  spring-smooth
`;

const Ring = tiwi.view`
  absolute
  rounded-full
  border-[10px]
  border-black
`;

//
// Component.
//

export const BarFillet: FC<BarFilletProps> = props => {
  const { side, x, y, isShown } = props;
  const r = BAR_FILLET;
  // The hole's middle at the box's bottom corner away from the shape.
  const cx = side === "start" ? 0 : r;

  return (
    <Box role="none" style={{ abs: [x, y], w: r, h: r, opacity: isShown ? 1 : 0 }}>
      <Ring role="none" style={{ abs: [cx - 2 * r, r - 2 * r], w: 4 * r, h: 4 * r }} />
    </Box>
  );
};
