// One app of the switcher's row: its icon, and under it the name of the selected one. The selected
// one has the fill behind both that a selected app has in the launcher's grid; in a cell too
// narrow for a name, behind the icon alone, with the name under it.
import type { FC } from "react";
import { Pressable } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { SwitcherPicture } from "./switcherPicture.tsx";
import type { SwitchItem } from "./useSwitcher.ts";

//
// Constants.
//

//
// Props.
//

interface SwitcherCellProps {
  readonly item: SwitchItem;
  readonly width: number;
  readonly iconSize: number;
  /** Where the name starts, from the cell's start: it stays inside the panel at the row's ends. */
  readonly nameStart: number;
  readonly nameWidth: number;
  readonly isSelected: boolean;
  readonly testID: string;
  readonly onPick: () => void;
}

//
// Style.
//

const Cell = tiwi(Pressable)`
  relative
  flex
  flex-col
  shrink-0
  items-center
  justify-start
`;

const Fill = tiwi.view`
  absolute
  rounded-2xl
  corner-continuous
  bg-fill-3
`;

const Name = tiwi.text`
  absolute
  text-xs
  text-primary
  text-center
  truncate
`;

//
// Component.
//

export const SwitcherCell: FC<SwitcherCellProps> = props => {
  const { item, width, iconSize, nameStart, nameWidth, isSelected, testID, onPick } = props;
  const inset = (width - iconSize) / 2;
  const isNarrow = width < 72;
  const height = iconSize + inset + 28;

  return (
    <Cell label={item.name} isSelected={isSelected} isFocusable={false} style={{ w: width, h: height, pt: inset }} testID={testID} onPress={onPick}>
      {isSelected ? <Fill role="none" style={{ abs: [0, 0], w: width, h: isNarrow ? width : height }} /> : null}
      <SwitcherPicture icon={item.icon} size={iconSize} mark={item.mark} />
      {isSelected ? <Name role="none" style={{ abs: [nameStart, isNarrow ? width + 4 : inset + iconSize + 4], w: nameWidth }}>{item.name}</Name> : null}
    </Cell>
  );
};
