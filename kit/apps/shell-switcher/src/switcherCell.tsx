// One app of the switcher's row: a tile that hugs its icon, filled when it is the selected one, and
// below it a line that holds the selected one's name, so that nothing moves with the selection.
import type { FC } from "react";
import { Pressable } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { SwitcherPicture } from "./switcherPicture.tsx";
import type { SwitchItem } from "./useSwitcher.ts";

//
// Constants.
//

// The drawn icons keep a margin in their file: the face is 832 of 1024.
const FACE = 832 / 1024;
const NAME_LINE = 22;

//
// Props.
//

interface SwitcherCellProps {
  readonly item: SwitchItem;
  /** The side of the tile, and of the icon's face in it. */
  readonly tile: number;
  readonly icon: number;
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

// A short name is in the middle of its room; a long one fills it from its start and fades at its end.
const NameRoom = tiwi.view`
  absolute
  flex
  flex-row
  justify-center
`;

const Name = tiwi.text`
  min-w-0
  text-xs
  text-primary
  truncate-fade
`;

//
// Component.
//

export const SwitcherCell: FC<SwitcherCellProps> = props => {
  const { item, tile, icon, nameStart, nameWidth, isSelected, testID, onPick } = props;
  const size = Math.round(icon / FACE);
  const inset = (tile - size) / 2;

  return (
    <Cell label={item.name} isSelected={isSelected} isFocusable={false} style={{ w: tile, h: tile + NAME_LINE, pt: inset }} testID={testID} onPress={onPick}>
      {isSelected ? <Fill role="none" style={{ abs: [0, 0], w: tile, h: tile }} /> : null}
      <SwitcherPicture icon={item.icon} size={size} isStuck={item.isStuck} isAsking={item.isAsking} />
      {isSelected ? (
        <NameRoom role="none" style={{ abs: [nameStart, tile + 4], w: nameWidth }}>
          <Name role="none">{item.name}</Name>
        </NameRoom>
      ) : null}
    </Cell>
  );
};
