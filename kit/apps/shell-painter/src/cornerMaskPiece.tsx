// The mask of a window's top-left corner for a frame the compositor draws (docs/painter.md), in
// its alpha: the window's continuous corner at the radius asked, opaque inside the window, clear
// outside. The compositor turns it for the other corners.
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";

//
// Props.
//

interface CornerMaskPieceProps {
  /** The corner radius, in points. */
  readonly radius: number;
}

//
// Style.
//

const Ground = tiwi.view`
  w-full
  h-full
  overflow-hidden
`;

// Four times the piece, so that only its top-left corner falls within it.
const Window = tiwi.view`
  w-[400%]
  h-[400%]
  bg-black
  corner-continuous
`;

//
// Component.
//

export const CornerMaskPiece: FC<CornerMaskPieceProps> = props => {
  const { radius } = props;

  return (
    <Ground>
      <Window style={{ radius }} />
    </Ground>
  );
};
