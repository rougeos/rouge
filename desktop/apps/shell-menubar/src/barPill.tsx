// The black of a shape that comes out of the bar (T555), and the light edge it has so that it is seen
// over dark windows and pictures (T2915; the owner, 2026-12-31: "adding a little grey transparent
// border on the expanded now playing (and other such pills) so that they're visible on top of dark
// content."). The overlay's pill and the now-playing panel start from it, so that all have the same.
//
// The edge is a border of the shape's own, inside it, so it follows its continuous corners and costs
// no layer. It is not there while the shape is in the bar, where black on black hides it: it fades in
// once the shape has started to grow, and out as it goes back, on the shape's own spring (a shape
// gives it as its `spring`), so that the shape's motion is what it was.
import { createContext } from "react";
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

//
// Style.
//

export const BarPill = tiwi.view`
  overflow-hidden
  bg-black
  corner-continuous
  corner-smoothing-bar-pill

  ${{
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
