// Look A: one row of the apps' icons in the middle of the screen. With more than fit, the icons
// shrink so that all stay in one row; past the smallest size a second row begins.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { SwitcherCell } from "./switcherCell.tsx";
import type { SwitchItem } from "./useSwitcher.ts";

//
// Constants.
//

const PAD = 24, GAP = 8, CELL = 96, SMALLEST_CELL = 48, NAME_ROOM = 160;
/** The room the panel leaves on each side of the screen. */
const AROUND = 48;

//
// Props.
//

interface SwitcherRowProps {
  readonly items: readonly SwitchItem[];
  readonly selected: number;
  readonly screenWidth: number;
  readonly testID: string;
  readonly onPick: (id: string) => void;
}

//
// Style.
//

const Plate = tiwi(Column)`
  p-6
  gap-2
  rounded-[18px]
  corner-continuous
  bg-material
  backdrop-material
  border-hairline
  border-line-1
  shadow-floating
`;

const Line = tiwi(Row)`
  shrink-0
  gap-2
`;

//
// Component.
//

export const SwitcherRow: FC<SwitcherRowProps> = props => {
  const { items, selected, screenWidth, testID, onPick } = props;
  const room = screenWidth - 2 * AROUND - 2 * PAD;
  const width = Math.max(SMALLEST_CELL, Math.min(CELL, Math.floor((room + GAP) / items.length) - GAP));
  // A cell keeps 12 around its icon, and 6 once it is narrow, so that the icon shrinks less.
  const iconSize = width - (width >= 72 ? 24 : 12);
  const perLine = Math.min(items.length, Math.floor((room + GAP) / (width + GAP)));
  const panelWidth = perLine * (width + GAP) - GAP + 2 * PAD;

  // The name is centered under its cell, and kept 8 inside the panel.
  const nameWidth = Math.min(NAME_ROOM, panelWidth - 16);
  const nameStart = (column: number) => {
    const cellStart = PAD + column * (width + GAP);
    const centered = cellStart + (width - nameWidth) / 2;
    return Math.max(8, Math.min(panelWidth - 8 - nameWidth, centered)) - cellStart;
  };

  return (
    <Plate role="listbox" aria-label={t`Switch Apps`} testID={testID} style={{ w: panelWidth }}>
      {Array.from({ length: Math.ceil(items.length / perLine) }, (_, line) => (
        <Line key={line} role="none">
          {items.slice(line * perLine, (line + 1) * perLine).map((item, column) => (
            <SwitcherCell
              key={item.id}
              item={item}
              width={width}
              iconSize={iconSize}
              nameStart={nameStart(column)}
              nameWidth={nameWidth}
              isSelected={line * perLine + column === selected}
              testID={`${testID}-${item.id}`}
              onPick={() => onPick(item.id)}
            />
          ))}
        </Line>
      ))}
    </Plate>
  );
};
