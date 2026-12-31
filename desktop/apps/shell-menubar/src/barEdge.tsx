// The light edge of a black shape that comes out of the bar (T555), so that it is seen over dark
// windows and pictures (T2915; the owner, 2026-12-31: "adding a little grey transparent border on the
// expanded now playing (and other such pills) so that they're visible on top of dark content."). The
// overlay's pill and the now-playing panel lay it over their shape, so that all have the same.
//
// It is drawn only under the bar's lower line: it is a layer of its own, clipped there, over the shape
// and moving as it does, on the same spring. So what of the shape is below the bar has its edge, on the
// way out and on the way back, and nothing of it is ever drawn on the bar. It fades in once the shape
// has started to grow, and out as it goes back.
import { createContext, useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** DESIGN ROUND (T2915): the edges being compared, and how much the motion is slowed down. */
export interface PillRound {
  readonly rim: "hairline" | "point" | "faint" | "none";
  readonly slow: number;
}

//
// Constants.
//

/** DESIGN ROUND (T2915): lets the canvas show each option on the real components. */
export const PillRoundContext = createContext<PillRound>({ rim: "hairline", slow: 1 });

/** How far the clip reaches to each side of the shape's place, and under the bar: past any shape. */
const REACH = 1000;

//
// Props.
//

interface BarEdgeProps {
  /** The shape's box now, as it is asked to be: in the parent's points. */
  readonly box: { readonly x: number; readonly y: number; readonly w: number; readonly h: number };
  /** The bar's lower line, in the parent's points. */
  readonly line: number;
  /** The shape's spring. */
  readonly spring: [number, number];
  readonly isShown: boolean;
  /** Whether the shape's ends are round; else its corners are the panel's. */
  readonly isPill: boolean;
  readonly testID: string;
}

//
// Style.
//

const Clip = tiwi.view`
  absolute
  overflow-hidden
`;

const Mover = tiwi.view`
  absolute
`;

// The shape's own corners.
const Line = tiwi.view`
  w-full
  h-full
  corner-continuous
  corner-smoothing-bar-pill

  ${{
    corners: {
      pill: `rounded-full`,
      panel: `rounded-[22px]`,
    },
    edge: {
      "hairline-in": `border-hairline border-white/20`,
      "hairline-out": `border-hairline border-white/0`,
      "point-in": `border border-white/20`,
      "point-out": `border border-white/0`,
      "faint-in": `border border-white/10`,
      "faint-out": `border border-white/0`,
      "none-in": ``,
      "none-out": ``,
    },
  }}
`;

//
// Component.
//

export const BarEdge: FC<BarEdgeProps> = props => {
  const { box, line, spring, isShown, isPill, testID } = props;
  const { rim } = useContext(PillRoundContext);

  return (
    <Clip role="none" style={{ abs: [-REACH, line], w: 2 * REACH, h: REACH }}>
      <Mover role="none" spring={spring} style={{ abs: [box.x + REACH, box.y - line], w: box.w, h: box.h }}>
        <Line role="none" testID={testID} spring={spring} $corners={isPill ? "pill" : "panel"} $edge={`${rim}-${isShown ? "in" : "out"}`} />
      </Mover>
    </Clip>
  );
};
