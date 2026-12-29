// Look A: one row of the apps' icons in the middle of the screen, large, each in a tile that hugs
// it. With more than fit, icon and padding give way together; before the icon gets small, the apps
// split evenly into one more row. The selected one's name stands below its tile.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { SwitcherCell } from "./switcherCell.tsx";
import type { SwitchItem } from "./switchItems.ts";

//
// Constants.
//

// Sizes of the icon's face, without the margin its file keeps around it.
const ICON = 72, SMALLEST_ICON = 44, PADDING = 10;
const PAD = 24, GAP = 4, NAME_ROOM = 200;
/** The room the panel leaves on each side of the screen. */
const AROUND = 48;

const paddingFor = (icon: number) => Math.round((icon * PADDING) / ICON);
/** The largest icon with which so many tiles fit in a row. */
const iconFor = (count: number, room: number) => Math.floor(((room + GAP) / count - GAP) / (1 + (2 * PADDING) / ICON));

//
// Props.
//

interface SwitcherRowProps {
  readonly items: readonly SwitchItem[];
  readonly selected: number;
  readonly width: number;
  readonly testID: string;
  readonly onPick: (index: number) => void;
}

//
// Style.
//

const Plate = tiwi(Column)`
  px-6
  pt-6
  pb-1.5
  gap-1
  rounded-[18px]
  corner-continuous
  bg-chrome
  translucent:bg-material
  border-hairline
  border-line-1
  shadow-floating
`;

const Line = tiwi(Row)`
  shrink-0
  gap-1
`;

//
// Component.
//

export const SwitcherRow: FC<SwitcherRowProps> = props => {
  const { items, selected, width, testID, onPick } = props;
  const room = width - 2 * AROUND - 2 * PAD;
  let lines = 1;
  while (iconFor(Math.ceil(items.length / lines), room) < SMALLEST_ICON && lines < items.length) {
    lines += 1;
  }
  const perLine = Math.ceil(items.length / lines);
  const icon = Math.min(ICON, iconFor(perLine, room));
  const tile = icon + 2 * paddingFor(icon);
  const panelWidth = perLine * (tile + GAP) - GAP + 2 * PAD;

  // The name is centered under its tile, and kept 8 inside the panel.
  const nameWidth = Math.min(NAME_ROOM, panelWidth - 16);
  const nameStart = (column: number) => {
    const cellStart = PAD + column * (tile + GAP);
    const centered = cellStart + (tile - nameWidth) / 2;
    return Math.max(8, Math.min(panelWidth - 8 - nameWidth, centered)) - cellStart;
  };

  return (
    <Plate isWindowMaterial takesPointer role="listbox" aria-label={t`Switch Apps`} testID={testID} style={{ w: panelWidth }}>
      {Array.from({ length: lines }, (_, line) => (
        <Line key={line} role="none">
          {items.slice(line * perLine, (line + 1) * perLine).map((item, column) => (
            <SwitcherCell
              key={item.key}
              item={item}
              tile={tile}
              icon={icon}
              nameStart={nameStart(column)}
              nameWidth={nameWidth}
              isSelected={line * perLine + column === selected}
              testID={`${testID}-${item.key}`}
              onPick={() => onPick(line * perLine + column)}
            />
          ))}
        </Line>
      ))}
    </Plate>
  );
};
