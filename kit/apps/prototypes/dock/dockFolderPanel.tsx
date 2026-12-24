// A pinned folder open above the dock (T774, T780): its newest items, as a grid of pictures or as a
// list, both the same height and with the same header, so that only the way the items are shown is
// compared. A name that does not fit is cut in its middle, so that the kind of file stays (T861), and
// the pointer resting on it shows it whole. A download under way is first. A press on an item opens it; the folder itself opens in
// Files from the header. It appears at once, as every popover does (D70).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, plural, t } from "@rouge-kit/intl";
import { Button, Column, CutTextTooltip, Popover, Pressable, Row } from "@rouge-kit/components";
import type { PinnedFolder } from "./dock-apps.ts";
import type { FolderLayout } from "./dock-choices.ts";
import { FileThumb } from "./fileThumb.tsx";

//
// Constants.
//

const COLUMNS = 4;
/** A row's height as a grid and as a list: twelve items are as tall in both. */
const GRID_ROW = 104, LIST_ROW = 26;

//
// Props.
//

interface DockFolderPanelProps {
  readonly folder: PinnedFolder;
  readonly layout: FolderLayout;
  /** The key of the element it opens above. */
  readonly anchor: string;
  readonly testID: string;
  readonly onClose: () => void;
}

//
// Style.
//

const Header = tiwi(Row)`
  items-center
  gap-2
  ps-1.5
  pb-2
`;

const Name = tiwi.text`
  text-[13px]
  leading-[18px]
  font-semibold
  text-primary
`;

const Count = tiwi.text`
  grow
  text-xs
  text-secondary
`;

const Download = tiwi(Column)`
  gap-1
  px-2
  py-1.5
  mb-2
  rounded-lg
  corner-continuous
  bg-fill-1
`;

const DownloadLine = tiwi(Row)`
  items-center
  justify-between
  gap-3
`;

const Track = tiwi.view`
  h-1
  rounded-full
  overflow-hidden
  bg-fill-3
`;

const Done = tiwi.view`
  h-1
  rounded-full
  bg-accent
`;

// The items' room, given: what shows a cut name whole fills the room it stands in and has none itself.
const Items = tiwi(Column)`
  w-[400px]
`;

const Grid = tiwi(Row)`
  flex-wrap
`;

const GridItem = tiwi(Pressable)`
  flex
  flex-col
  items-center
  gap-1.5
  w-[100px]
  px-1.5
  pt-2
  rounded-lg
  corner-continuous
  active:bg-fill-2
`;

const GridName = tiwi.text`
  w-full
  text-center
  text-xs
  text-primary
  line-clamp-2
  truncate-middle
`;

const ListItem = tiwi(Pressable)`
  flex
  flex-row
  items-center
  gap-2
  px-2
  rounded-md
  corner-continuous
  active:bg-fill-2
`;

const ListName = tiwi.text`
  grow
  min-w-0
  truncate-middle
  text-[13px]
  leading-[18px]
  text-primary
`;

const Detail = tiwi.text`
  shrink-0
  text-xs
  text-secondary
  tabular-nums

  ${{
    column: {
      when: "w-[88px]",
      size: "w-[52px] text-end",
      left: "",
    },
  }}
`;

//
// Component.
//

export const DockFolderPanel: FC<DockFolderPanelProps> = props => {
  const { folder, layout, anchor, testID, onClose } = props;
  const { count, download } = folder;
  const height = layout === "grid" ? Math.ceil(folder.items.length / COLUMNS) * GRID_ROW : folder.items.length * LIST_ROW;

  return (
    <Popover label={folder.name} anchor={anchor} side="top" align="center" testID={testID} onClose={onClose}>
      <Header>
        <Name>{folder.name}</Name>
        <Count>{plural(count, { one: "# item", other: "# items" })}</Count>
        <Button size="small" testID={`${testID}-files`} onPress={onClose}><Tr>Open in Files</Tr></Button>
      </Header>
      {download ? (
        <Download>
          <DownloadLine><ListName>{download.name}</ListName><Detail $column="left">{download.left}</Detail></DownloadLine>
          <Track role="none"><Done role="none" style={{ w: `${download.share * 100}%` }} /></Track>
        </Download>
      ) : null}
      <Items style={{ h: height }}>
        <CutTextTooltip isEnabled testID={`${testID}-names`}>
          {layout === "grid" ? (
            <Grid>
              {folder.items.map(item => (
                <GridItem key={item.id} style={{ h: GRID_ROW }} label={item.name} testID={`${testID}-${item.id}`} onPress={onClose}>
                  <FileThumb item={item} size={48} />
                  <GridName>{item.name}</GridName>
                </GridItem>
              ))}
            </Grid>
          ) : (
            folder.items.map(item => (
              <ListItem key={item.id} style={{ h: LIST_ROW }} label={item.name} testID={`${testID}-${item.id}`} onPress={onClose}>
                <FileThumb item={item} size={18} />
                <ListName>{item.name}</ListName>
                <Detail $column="when">{item.when}</Detail>
                <Detail $column="size">{item.size}</Detail>
              </ListItem>
            ))
          )}
        </CutTextTooltip>
      </Items>
    </Popover>
  );
};
