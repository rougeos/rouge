// A tile with an arrow, held pressed with no pointer (T2746): the arrow and the toggle beside it, on
// and off and while it connects. On the column's black, which is the dark appearance in either mode.
// "Today" is the arrow as it was, drawn again here, since the tile has the new one.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Icon, Preview, Row, type ForcedState } from "@rouge-kit/components";
import { chevronDown, wifi } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { QuickTile, type QuickTileState } from "./quickTile.tsx";

//
// Constants.
//

const STATES: readonly (readonly [state: QuickTileState, status: string])[] = [["on", "Home"], ["off", "Off"], ["busy", "Connecting…"]];

/** What is held in each column: nothing, the arrow, the arrow with its menu open, the toggle. */
const HELD: readonly (readonly [label: string, part: "none" | "-detail" | "", state: ForcedState])[] = [
  ["At rest", "none", "press"],
  ["Arrow pressed", "-detail", "press"],
  ["Arrow's menu open", "-detail", "open"],
  ["Toggle pressed", "", "press"],
];

//
// Style.
//

const Black = tiwi(Column)`
  gap-2
  p-4
  bg-black
  rounded-xl
`;

const Line = tiwi(Row)`
  gap-2
`;

const Label = tiwi.text`
  w-[176px]
  text-xs
  text-secondary
`;

// The end of yesterday's tile: its edge of 1.5 pt stayed round the arrow's pressed fill.
const Old = tiwi(Row)`
  w-[176px]
  h-14
  justify-end
  items-stretch
  rounded-[18px]
  corner-continuous
  overflow-hidden
  border-[1.5px]
  border-transparent

  ${{
    on: `
      bg-accent
      text-accent-ink
    `,
  }}
`;

const OldOff = tiwi(Old)`
  bg-fill-2
  text-primary
`;

const OldArrow = tiwi.view`
  flex
  items-center
  justify-center
  w-7
  border-s-hairline
  border-black/15
  bg-accent-active
`;

const OldArrowOff = tiwi.view`
  flex
  items-center
  justify-center
  w-7
  border-s-hairline
  border-line-1
  bg-fill-3
`;

//
// Component.
//

const Tiles: FC = () => (
  <Black appearance="dark">
    <Line role="none">
      <Label>Today, arrow pressed</Label>
    </Line>
    <Line role="none">
      <Old role="none" $on><OldArrow role="none"><Icon icon={chevronDown} size={14} stroke={2} /></OldArrow></Old>
      <OldOff role="none"><OldArrowOff role="none"><Icon icon={chevronDown} size={14} stroke={2} /></OldArrowOff></OldOff>
    </Line>
    <Line role="none">
      {HELD.map(([label]) => <Label key={label}>{label}</Label>)}
    </Line>
    {STATES.map(([state, status]) => (
      <Line key={state} role="none">
        {HELD.map(([label, part, forced], column) => {
          const id = `pressed-${state}-${column}`;
          return (
            <Preview key={label} forced={part === "none" ? {} : { [`${id}${part}`]: [forced] }}>
              <QuickTile label="Wi-Fi" status={status} icon={wifi} state={state} menuLabel="Wi-Fi Options" menu={[]} isFixedWidth testID={id} onToggle={() => undefined} onMenu={() => undefined} />
            </Preview>
          );
        })}
      </Line>
    ))}
  </Black>
);

export const PressedArrow = entry("Control Center: a tile's arrow held pressed (T2746)", () => <Tiles />, { group: "Desktop/Control Center", size: [4 * 176 + 3 * 8 + 32 + 48, 400], padding: 24, background: "sunken" });
