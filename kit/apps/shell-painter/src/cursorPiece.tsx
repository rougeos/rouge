// A cursor of our set (kit/design/cursors/ours, T312) for the compositor (docs/painter.md): its
// drawing at the size asked, each layer an icon of the layer's path data over the whole box, back
// to front. The drawings come from the set's SVGs (scripts/cursors.mjs writes cursorSet.ts); a
// cursor is the same in light and dark, and the accent is the theme's.
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";
import type { CursorDrawing } from "./cursorSet.ts";

//
// Props.
//

interface CursorPieceProps {
  readonly drawing: CursorDrawing;
  /** The box asked, in points: the drawing is scaled to its width. */
  readonly width: number;
}

//
// Style.
//

const Box = tiwi.view`
  w-full
  h-full
  overflow-hidden
`;

const Layer = tiwi.icon`
  absolute
  left-0
  top-0

  ${{
    ink: {
      white: `text-white`,
      black: `text-black`,
      gray: `text-[#828282]`,
      red: `text-[#ff453a]`,
      accent: `text-accent`,
    },
  }}
`;

//
// Component.
//

export const CursorPiece: FC<CursorPieceProps> = props => {
  const { drawing, width } = props;
  // An icon's grid is square: the drawing's larger side, from the box's corner.
  const grid = Math.max(drawing.width, drawing.height);
  const side = (grid * width) / drawing.width;

  return (
    <Box role="none">
      {drawing.layers.map((layer, i) => (
        <Layer
          key={i}
          $ink={layer.ink}
          glyph={{ v: grid, o: layer.d, f: layer.d }}
          filled={layer.stroke === undefined}
          stroke={layer.stroke}
          style={{ w: side, h: side }}
          role="none"
        />
      ))}
    </Box>
  );
};
