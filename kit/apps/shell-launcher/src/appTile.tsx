// One app in the launcher's grid: its icon over its name, on one line, cut where it is too long. The
// selection is a fill behind both. It never takes the focus, which is the field's.
import type { FC } from "react";
import { AppIcon, Icon, Pressable } from "@rouge-kit/components";
import { appWindow } from "@rouge-kit/icons";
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
  justify-center
  shrink-0
  w-24
  h-[88px]
  gap-1.5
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
  truncate
`;

//
// Component.
//

export const AppTile: FC<AppTileProps> = props => {
  const { app, isSelected, testID, onOpen } = props;

  return (
    <Cell label={app.name} isSelected={isSelected} isFocusable={false} testID={testID} $selected={isSelected} onPress={() => onOpen(app)}>
      <AppIcon icon={app.icon} size={ICON_SIZE} standIn={<Icon icon={appWindow} size={ICON_SIZE} stroke={1} />} />
      <Name role="none">{app.name}</Name>
    </Cell>
  );
};
