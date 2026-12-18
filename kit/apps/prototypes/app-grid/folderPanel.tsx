// An open group of the app grid (T204): its name over its apps, on a rounded plate of the popup
// material over the grid, which is dimmed behind a scrim; a press on the scrim closes it, as
// Launchpad's and GNOME's open folders do. The keyboard stays with the launcher, which moves the
// selection inside the group (gridNavigation.ts) while it is open.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import type { GridItem, LauncherFolder } from "./apps.ts";
import { AppGrid } from "./appGrid.tsx";
import type { AppTileSize } from "./appTile.tsx";

//
// Props.
//

interface FolderPanelProps {
  readonly folder: LauncherFolder;
  readonly size: AppTileSize;
  readonly columns: number;
  readonly selected: number;
  readonly showsPointer?: boolean;
  readonly testID: string;
  readonly onOpen: (index: number) => void;
  readonly onClose: () => void;
}

//
// Style.
//

const Scrim = tiwi.view`
  absolute
  inset-0
  flex
  items-center
  justify-center
  bg-scrim
`;

const Plate = tiwi(Column)`
  items-center
  gap-4
  p-6
  rounded-3xl
  corner-continuous
  bg-frosted-2
  backdrop-blur-popup
  border-hairline
  border-line-1
  shadow-floating
`;

const Title = tiwi.text`
  text-lg
  font-semibold
  text-primary
`;

//
// Component.
//

/** A press on the plate between its cells stays on it, so that only the scrim closes the group. */
const keep = () => {};

export const FolderPanel: FC<FolderPanelProps> = props => {
  const { folder, size, columns, selected, showsPointer, testID, onOpen, onClose } = props;
  const items: GridItem[] = folder.apps.map(app => ({ kind: "app", app }));
  const rows = Math.ceil(items.length / columns);

  return (
    <Scrim role="none" focusable={false} testID={`${testID}-scrim`} onPress={onClose}>
      <Plate role="group" aria-label={folder.name} focusable={false} testID={testID} onPress={keep}>
        <Title role="heading">{folder.name}</Title>
        <AppGrid
          items={items}
          columns={columns}
          rows={rows}
          size={size}
          gap={[8, 8]}
          page={0}
          selected={selected}
          showsPointer={showsPointer}
          testID={`${testID}-grid`}
          onOpen={onOpen}
        />
      </Plate>
    </Scrim>
  );
};
