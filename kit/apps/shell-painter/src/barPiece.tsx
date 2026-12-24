// A piece of the title bar of a frame the compositor draws (docs/painter.md): its start, its
// middle (which the compositor stretches) or its end. The bar of the window frame's divided layout
// with no toolbar (windowFrame.tsx): the bar's tone and the line under it, and the light line just
// inside the window's edge along its top, and along the start's or the end's outer side. The compositor rounds the
// top corners of the start and the end with the corner mask (cornerMaskPiece.tsx).
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";

//
// Props.
//

interface BarPieceProps {
  readonly part: "start" | "middle" | "end";
}

//
// Style.
//

const Tone = tiwi.view`
  w-full
  h-full
  bg-surface-2
  border-b
  border-line-0
`;

// The line inside the window's edge, a ring around the window: only its top, and the outer side of the
// start or end, fall within the piece.
const Edge = tiwi.view`
  absolute
  top-0
  border-hairline
  border-window-rim

  ${{
    part: {
      start: `
        left-0
        -right-1
        -bottom-1
      `,
      middle: `
        -left-1
        -right-1
        -bottom-1
      `,
      end: `
        -left-1
        right-0
        -bottom-1
      `,
    },
  }}
`;

//
// Component.
//

export const BarPiece: FC<BarPieceProps> = props => {
  const { part } = props;

  return (
    <Tone>
      <Edge $part={part} />
    </Tone>
  );
};
