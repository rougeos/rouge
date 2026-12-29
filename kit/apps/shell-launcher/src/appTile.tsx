// One app in the launcher's grid: its icon over its name, which has two lines and is cut in the middle
// where it needs more, as in the library's icon grid (T2475). Every cell has room for both, so that
// icons stand in a line whatever their names need. The selection is a fill behind both. It never takes
// the focus, which is the field's.
import type { FC } from "react";
import { AppIcon, Pressable } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { ICON_SIZE } from "./iconSize.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Props.
//

interface AppTileProps {
  readonly app: LauncherApp;
  readonly isSelected: boolean;
  readonly testID: string;
  readonly onOpen: (app: LauncherApp) => void;
}

//
// Style.
//

const Cell = tiwi(Pressable)`
  flex
  flex-col
  min-w-0
  items-center
  shrink-0
  w-24
  h-[88px]
  pt-1
  gap-0.5
  px-0.5
  rounded-2xl
  corner-continuous
  text-secondary-material
  active:bg-fill-3

  ${{
    selected: `bg-fill-3`,
  }}
`;

const Name = tiwi.text`
  max-w-full
  text-xs
  text-primary
  text-center
  whitespace-normal
  line-clamp-2
  truncate-middle
`;

//
// Component.
//

export const AppTile: FC<AppTileProps> = props => {
  const { app, isSelected, testID, onOpen } = props;

  return (
    <Cell label={app.name} isSelected={isSelected} isFocusable={false} testID={testID} $selected={isSelected} onPress={() => onOpen(app)}>
      <AppIcon icon={app.icon} size={ICON_SIZE} />
      <Name role="none">{app.name}</Name>
    </Cell>
  );
};
