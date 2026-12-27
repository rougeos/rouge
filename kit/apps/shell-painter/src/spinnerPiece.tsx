// The spinner the compositor shows over a window whose app is not answering (D202; desktop/
// compositor/docs/window-frames.md), as the one sheet it asks for: square cells, `columns` a row,
// left to right then top to bottom, the first `phases` of them one clockwise turn. The compositor
// copies one cell a frame by its clock; the cells after the last phase are left clear.
import { Row, Column } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";
import { SpinnerPhase } from "./spinnerPhase.tsx";

//
// Props.
//

interface SpinnerPieceProps {
  /** The sheet's side, in points. */
  readonly side: number;
  readonly phases: number;
  readonly columns: number;
  readonly isOverWindow: boolean;
}

//
// Style.
//

const Sheet = tiwi(Column)`
  w-full
  h-full
`;

const Line = tiwi(Row)`
  shrink-0
`;

//
// Component.
//

export const SpinnerPiece: FC<SpinnerPieceProps> = props => {
  const { side, phases, columns, isOverWindow } = props;
  const cell = side / columns;
  const rows = Math.ceil(phases / columns);

  return (
    <Sheet role="none">
      {Array.from({ length: rows }, (_, row) => (
        <Line key={row} style={{ h: cell }} role="none">
          {Array.from({ length: Math.min(columns, phases - row * columns) }, (_, col) => (
            <SpinnerPhase key={col} side={cell} phase={row * columns + col} phases={phases} isOverWindow={isOverWindow} />
          ))}
        </Line>
      ))}
    </Sheet>
  );
};
