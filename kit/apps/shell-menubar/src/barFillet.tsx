// The inside curve where a black shape that hangs from the bar meets the bar's lower edge (T555; the
// prototype's BarFillet, T313): a quarter of black between the shape's side and the bar, so that the
// two read as one shape and not as a box stuck under a bar. It is the outside of a circle in a square
// box: a black ring around a hole of the curve's radius, clipped to the box.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface BarFilletProps {
  /** Which side of the hanging shape it is on: before it or after it. */
  readonly side: "start" | "end";
  /** Shown while the shape hangs below the bar; it fades out as the shape goes back into it. */
  readonly isShown: boolean;
  /** The bar's lower edge, in the parent's points. */
  readonly top: number;
}

//
// Style.
//

// It moves with the shape it belongs to, on the same spring.
const Box = tiwi.view`
  relative
  shrink-0
  w-[10px]
  h-[10px]
  overflow-hidden
  transition
  spring-smooth

  ${{
    shown: {
      yes: `opacity-100`,
      no: `opacity-0`,
    },
  }}
`;

// The hole's middle is at the box's bottom corner away from the shape.
const Ring = tiwi.view`
  absolute
  top-[-10px]
  w-[40px]
  h-[40px]
  rounded-full
  border-[10px]
  border-black

  ${{
    side: {
      start: `left-[-20px]`,
      end: `left-[-10px]`,
    },
  }}
`;

//
// Component.
//

export const BarFillet: FC<BarFilletProps> = props => {
  const { side, isShown, top } = props;

  return (
    <Box role="none" $shown={isShown ? "yes" : "no"} style={{ mt: top }}>
      <Ring role="none" $side={side} />
    </Box>
  );
};
