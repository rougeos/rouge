// One cell of the app grid (T204): an app's or a group's icon over its name, one line, cut with
// an ellipsis (its whole name is its accessible name). A press opens it; the keyboard's selection
// is a rounded fill behind the cell, which is how the grid shows where the keyboard is, so the
// tile itself never takes the focus. Under the pointer it changes only when the canvas's
// "Pointer" knob asks for it (a fill-1 behind the cell, never on the selected one), the one use
// of hover put to the owner here; the pointer never moves the selection.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { itemName, type GridItem } from "./apps.ts";
import { AppIcon } from "./appIcon.tsx";
import { strings } from "./strings.ts";

//
// Types.
//

/** `small`: the panel's 96 by 88 cell with a 48 pt icon; `large`: the full-screen grids' 136 by
 *  124 cell with an 80 pt icon. */
export type AppTileSize = "small" | "large";

//
// Props.
//

interface AppTileProps {
  readonly item: GridItem;
  readonly size: AppTileSize;
  readonly isSelected: boolean;
  /** Draws a faint fill under the pointer (the canvas's knob; off by default). */
  readonly showsPointer?: boolean;
  readonly testID: string;
  readonly onPress: () => void;
}

//
// Style.
//

const Cell = tiwi(Column)`
  items-center
  justify-center
  shrink-0
  rounded-2xl
  corner-continuous
  active:bg-fill-3

  ${{
    size: {
      small: `
        w-24
        h-[88px]
        gap-1.5
        px-1.5
      `,
      large: `
        w-[136px]
        h-[124px]
        gap-2
        px-2
      `,
    },
    look: {
      rest: ``,
      pointer: `hover:bg-fill-1`,
      selected: `bg-fill-3`,
    },
  }}
`;

const Name = tiwi.text`
  max-w-full
  text-xs
  text-primary
  text-center
  truncate
`;

//
// Component.
//

export const AppTile: FC<AppTileProps> = props => {
  const { item, size, isSelected, showsPointer, testID, onPress } = props;
  const name = itemName(item);
  const label = item.kind === "folder" ? strings.folder(name, item.folder.apps.length) : name;

  return (
    <Cell
      role="button"
      aria-label={label}
      aria-selected={isSelected}
      focusable={false}
      testID={testID}
      onPress={onPress}
      $size={size}
      $look={isSelected ? "selected" : showsPointer ? "pointer" : "rest"}
    >
      <AppIcon item={item} size={size} />
      <Name role="none">{name}</Name>
    </Cell>
  );
};
