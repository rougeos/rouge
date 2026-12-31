// The inside curve where a black shape that hangs from the bar meets the bar's lower edge (T555; the
// prototype's BarFillet, T313): a quarter of black between the shape's side and the bar, so that the
// two read as one shape and not as a box stuck under a bar. It is the outside of a circle in a square
// box: a black ring around a hole of the curve's radius, clipped to the box.
import { useContext, type FC } from "react";
import { useDisplayScale } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PillRoundContext } from "./barEdge.tsx";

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

// The hanging shape's light edge along the curve (T2915): a circle just inside the black, round the
// same middle as the hole. The box is as much wider as the line and laps that much over the shape, so
// that the line reaches the shape's own.
const Edge = tiwi.view`
  absolute
  rounded-full

  ${{
    line: {
      hairline: `border-hairline border-white/20`,
      point: `border border-white/20`,
      faint: `border border-white/10`,
      none: `hidden`,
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

  const { rim } = useContext(PillRoundContext);
  const scale = useDisplayScale();
  // The line as wide as it is drawn: never under a screen pixel. A circle that much wider than the hole
  // keeps the whole line on the black, at a scale of 1 too.
  const line = rim === "hairline" ? Math.max(0.5, 1 / scale) : rim === "none" ? 0 : 1;
  const isStart = side === "start";

  return (
    <Box role="none" $shown={isShown ? "yes" : "no"} style={{ mt: top, w: 10 + line, ms: isStart ? 0 : -line, me: isStart ? -line : 0 }}>
      <Ring role="none" $side={side} style={isStart ? undefined : { abs: [-10 + line, -10] }} />
      <Edge role="none" $line={rim} style={{ abs: [isStart ? -10 - line : 0, -line], w: 20 + 2 * line, h: 20 + 2 * line }} />
    </Box>
  );
};
