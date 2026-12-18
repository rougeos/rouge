// An open group of the app grid (T204): its name over its apps, on a rounded plate of the popup
// material centered over the grid, which is dimmed by a scrim; a press on the scrim closes it, as
// Launchpad's and GNOME's open folders do. The scrim and the plate are siblings laid over the
// grid's area (`area`), so that a press on the plate between its cells closes nothing. The
// keyboard stays with the launcher, which moves the selection inside the group
// (gridNavigation.ts) while it is open.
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
  /** The grid's area it lies over, in points. */
  readonly area: { readonly w: number; readonly h: number };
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
  top-0
  start-0
  rounded-3xl
  corner-continuous
  bg-scrim
`;

const Plate = tiwi(Column)`
  absolute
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

/** A cell's width and height (appTile.tsx). */
const CELL: Record<AppTileSize, { readonly w: number; readonly h: number }> = { small: { w: 96, h: 88 }, large: { w: 136, h: 124 } };

export const FolderPanel: FC<FolderPanelProps> = props => {
  const { folder, size, columns, selected, area, showsPointer, testID, onOpen, onClose } = props;
  const items: GridItem[] = folder.apps.map(app => ({ kind: "app", app }));
  const rows = Math.ceil(items.length / columns);
  // 24 pt padding, a 28 pt title, 16 pt under it, 8 pt between cells.
  const w = columns * CELL[size].w + (columns - 1) * 8 + 48;
  const h = 28 + 16 + rows * CELL[size].h + (rows - 1) * 8 + 48;

  return (
    <>
      <Scrim role="none" focusable={false} testID={`${testID}-scrim`} onPress={onClose} style={{ w: area.w, h: area.h }} />
      <Plate role="group" aria-label={folder.name} testID={testID} style={{ abs: [Math.round((area.w - w) / 2), Math.round((area.h - h) / 2)], w, h }}>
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
    </>
  );
};
