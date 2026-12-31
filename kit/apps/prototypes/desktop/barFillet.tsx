// The inside curve where a black shape that hangs from the black bar meets the bar's lower edge
// (T313): a quarter of black between the shape's side and the bar, so the two read as one shape
// and not as a box stuck under a bar. It is part of the shape's side: it stands where the side
// meets the bar, in a corner laid beside the shape, and is as large as the shape hangs below the
// bar allows, so that nothing of it is there while nothing hangs (T614; the owner, 2026-12-31:
// "The inverse rounded corners appear by themselves, detached from the pill shape."). It is one
// drawing sized by its width, so it grows on the same spring as the shape, always solid. A
// circle, not yet a continuous curve: the liquid scene draws the continuous one (T226); this is
// the prototype's stand-in.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** How fast the title's shape grows, for T614's round: 0.15 s as today, 0.3 s, or 0.5 s. */
export type NotchTitlePace = "quick" | "standard" | "slow";

//
// Constants.
//

/** The fillet's radius at the shape's full drop, in points. */
export const BAR_FILLET = 10;

/** How far the drawing reaches in under the shape, as a share of the radius: black on black there.
 *  Without it a hair of what is behind shows between the two, where their edges fall on parts of a
 *  pixel. */
const UNDER = 0.3;

/** The square but for a quarter disc, about the bottom corner away from the shape, on a grid of
 *  ten units, with the part that lies under the shape beside it: black against the bar above and the
 *  shape's side. */
const GRID = BAR_FILLET * (1 + UNDER);
const CURVES = {
  start: { v: GRID, o: "", f: "M0 0H13V10H10A10 10 0 0 0 0 0Z" },
  end: { v: GRID, o: "", f: "M13 0H0V10H3A10 10 0 0 1 13 0Z" },
};

//
// Props.
//

interface BarFilletProps {
  /** Which side of the hanging shape it is on: before it (its curve opens to the start) or after. */
  readonly side: "start" | "end";
  /** The bar's lower edge, in the parent's points. */
  readonly y: number;
  /** How far the shape hangs below the bar, as a share of its full drop: 0 to 1. */
  readonly grown: number;
  /** How fast it moves, with its shape (T614's round). */
  readonly pace: NotchTitlePace | "held";
}

//
// Style.
//

// It moves with the shape it belongs to, in the same time.
const Curve = tiwi.icon`
  absolute
  text-black

  ${{
    // T614's round: the three speeds to choose from. The one chosen stays, and this goes.
    pace: {
      quick: `transition`,
      standard: `motion-resize`,
      slow: `spring-smooth`,
      held: ``,
    },
  }}
`;

//
// Component.
//

export const BarFillet: FC<BarFilletProps> = props => {
  const { side, y, grown, pace } = props;
  const r = BAR_FILLET * grown;
  const size = r * (1 + UNDER);
  // Its curve ends on the shape's side, which is the parent's edge toward it.
  const x = side === "start" ? BAR_FILLET - r : -r * UNDER;

  return <Curve role="none" glyph={CURVES[side]} $pace={pace} style={{ abs: [x, y], w: size, h: size }} />;
};
