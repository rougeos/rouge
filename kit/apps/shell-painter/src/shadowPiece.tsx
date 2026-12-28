// A window's shadow for a frame the compositor draws (docs/painter.md): the window's own shadow
// token (shadow-window, or shadow-window-inactive), cast by a clear box with the window's
// continuous corners, `reach` points in from every side of the piece. The compositor cuts it in
// nine and stretches its edges around the window. The shadow is dark inside the box too, since the
// box has no fill of its own: keeping it from under a see-through window is the compositor's part.
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";

//
// Props.
//

interface ShadowPieceProps {
  readonly isActive: boolean;
  /** The window's corner radius, in points. */
  readonly radius: number;
  /** How far in from each side the window's edge is, in points: the shadow's reach. */
  readonly reach: number;
}

//
// Style.
//

const Ground = tiwi.view`
  w-full
  h-full
`;

const Caster = tiwi.view`
  w-full
  h-full
  corner-continuous

  ${{
    focus: {
      active: "shadow-window",
      inactive: "shadow-window-inactive",
    },
  }}
`;

//
// Component.
//

export const ShadowPiece: FC<ShadowPieceProps> = props => {
  const { isActive, radius, reach } = props;

  return (
    <Ground style={{ pt: reach, pr: reach, pb: reach, pl: reach }}>
      <Caster $focus={isActive ? "active" : "inactive"} style={{ radius }} />
    </Ground>
  );
};
