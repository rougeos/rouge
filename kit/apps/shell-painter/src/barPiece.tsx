// A piece of the title bar of a frame the compositor draws (docs/painter.md): its start, its
// middle (which the compositor stretches) or its end, all three the same. The bar of the window
// frame's divided layout with no toolbar (windowFrame.tsx): the bar's tone and the line under it.
// The light line on the window's edge goes around the whole window, and is a piece of its own
// (rimPiece.tsx). The compositor rounds the top corners of the start and the end with the corner
// mask (cornerMaskPiece.tsx).
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";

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

//
// Component.
//

export const BarPiece: FC = () => <Tone />;
