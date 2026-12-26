// A pinned folder open above the dock (T774, T780): its newest items as large icons (as T777
// proposes for Files: 48 pt icon, 8 pt above and under, the name on two lines), on the dock's own material. A download under
// way is the first of them, with a bar under its icon. A press on an item opens it; the folder itself
// opens in Files from the header.
//
// The library's popover is opaque, so the surface is here, with the popover's measures.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, plural } from "@rouge-kit/intl";
import { Button, Column, CutTextTooltip, Pressable, Row } from "@rouge-kit/components";
import { OnMaterial } from "../../../packages/components/src/material-context.ts";
import { useInPreview } from "../../../packages/components/src/preview.tsx";
import type { PinnedFolder } from "./dock-apps.ts";
import { FileThumb } from "./fileThumb.tsx";

//
// Constants.
//

const COLUMNS = 4;
const ICON = 48;

//
// Props.
//

interface DockFolderPanelProps {
  readonly folder: PinnedFolder;
  /** The key of the element it opens above. */
  readonly anchor: string;
  /** The dock's own paint. */
  readonly material: Record<string, unknown>;
  readonly testID: string;
  readonly onClose: () => void;
}

//
// Style.
//

// 12 pt from its edge to what is seen in it, on every side: 4 here and 8 in the header and in each
// tile, so that a pressed tile's fill stands 4 inside the edge, as a menu's row does.
const Surface = tiwi.view`
  flex
  flex-col
  gap-1
  p-1
  rounded-xl
  corner-continuous
  text-primary
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
  enter-scale
  exit-scale
`;

const Header = tiwi(Row)`
  items-center
  gap-2
  px-2
  pt-2
`;

const Name = tiwi.text`
  text-xs
  font-semibold
`;

const Count = tiwi.text`
  grow
  text-xs
  text-secondary
`;

const Lines = tiwi(Column)`
  gap-2
`;

const Line = tiwi(Row)`
  items-start
`;

const Item = tiwi(Pressable)`
  flex
  flex-col
  items-center
  w-28
  h-[102px]
  px-2
  py-2
  gap-1.5
  rounded-lg
  corner-continuous
  active:bg-fill-2
`;

// The same tile for a file that is not there yet: it takes no press.
const Arriving = tiwi(Column)`
  text-secondary
  items-center
  w-28
  h-[102px]
  px-2
  py-2
  gap-1.5
`;

const ItemName = tiwi.text`
  w-full
  text-xs
  text-center
  whitespace-normal
  line-clamp-2
  truncate-middle
`;

//
// Component.
//

export const DockFolderPanel: FC<DockFolderPanelProps> = props => {
  const { folder, anchor, material, testID, onClose } = props;
  const { count, download, items } = folder;
  const isPreview = useInPreview();

  const tiles = items.map(item => (
    <Item key={item.id} label={item.name} testID={`${testID}-${item.id}`} onPress={onClose}>
      <FileThumb kind={item.kind} scene={item.scene} size={ICON} />
      <ItemName>{item.name}</ItemName>
    </Item>
  ));
  if (download) {
    tiles.unshift(
      <Arriving key="download" testID={`${testID}-download`}>
        <FileThumb kind={download.kind} scene={undefined} size={ICON} share={download.share} />
        <ItemName>{download.name}</ItemName>
      </Arriving>,
    );
  }
  const lines = Array.from({ length: Math.ceil(tiles.length / COLUMNS) }, (_, i) => tiles.slice(i * COLUMNS, (i + 1) * COLUMNS));

  return (
    <Surface
      role="dialog"
      aria-label={folder.name}
      overlay={{ anchor, side: "top", align: "center", gap: 4, modal: !isPreview }}
      style={material}
      testID={testID}
      onDismiss={isPreview ? undefined : onClose}
    >
      <OnMaterial.Provider value>
        <Header>
          <Name>{folder.name}</Name>
          <Count>{plural(count, { one: "# item", other: "# items" })}</Count>
          <Button variant="light" testID={`${testID}-files`} onPress={onClose}><Tr>Open in Files</Tr></Button>
        </Header>
        <CutTextTooltip isEnabled testID={`${testID}-names`}>
          <Lines>{lines.map((line, i) => <Line key={i}>{line}</Line>)}</Lines>
        </CutTextTooltip>
      </OnMaterial.Provider>
    </Surface>
  );
};
