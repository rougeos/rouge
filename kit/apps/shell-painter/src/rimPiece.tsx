// The light line just inside a window's edge, for a frame the compositor draws (docs/painter.md): the
// window frame's own ring (windowFrame.tsx) on a clear box with the window's continuous corners. The
// compositor cuts it in nine, as the shadow, and lays it around the whole window, over the app's
// content: one line that follows every corner.
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";

//
// Props.
//

interface RimPieceProps {
  /** The window's corner radius, in points. */
  readonly radius: number;
}

//
// Style.
//

const Rim = tiwi.view`
  w-full
  h-full
  corner-continuous
  ring-[0.5px]
  ring-window-rim
`;

//
// Component.
//

export const RimPiece: FC<RimPieceProps> = props => {
  const { radius } = props;

  return <Rim style={{ radius }} />;
};
