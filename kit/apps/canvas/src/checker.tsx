// The checker background: squares of two tones behind the entry, so what is see-through shows.
import { memo, type FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const CELL = 20;

//
// Props.
//

interface CheckerProps {
  readonly w: number;
  readonly h: number;
}

//
// Style.
//

const Board = tiwi.view`
  flex
  flex-col
  bg-surface-1
`;

const Line = tiwi.view`
  flex
  flex-row
`;

const Cell = tiwi.view`
  ${{
    shaded: "bg-fill-3",
  }}
`;

//
// Component.
//

const CheckerBody: FC<CheckerProps> = props => {
  const { w, h } = props;
  const rows = Math.ceil(h / CELL), cols = Math.ceil(w / CELL);
  return (
    <Board style={{ abs: [0, 0], w, h, clip: true }}>
      {Array.from({ length: rows }, (_, r) => (
        <Line key={r} style={{ h: CELL }}>
          {Array.from({ length: cols }, (_, c) => (
            <Cell key={c} $shaded={(r + c) % 2 === 1} style={{ w: CELL, h: CELL }} />
          ))}
        </Line>
      ))}
    </Board>
  );
};

export const Checker = memo(CheckerBody) as typeof CheckerBody;
