// A pinned folder open above the dock (T774, T780): its newest items as large icons, on the dock's own
// material, with a window's corners. A download under way is the first of them, with a bar in the place
// of its name's second line. A press on an item opens it; the folder itself opens in Files from the header.
//
// One measure, 16: from the edge to the title, the button and the names, between two names, and from
// a name to the picture under it. Half of it is the panel's and half a tile's own, so that a pressed
// tile's fill stands 8 inside the edge and its corners share their center with the panel's, as a
// window's content card does.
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
/** A name's width: a tile's (112) without its padding. */
const NAME_W = 96;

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

const Surface = tiwi.view`
  flex
  flex-col
  gap-2
  p-2
  rounded-window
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

// As high as its longest name: the last line ends 16 from the edge too.
const Line = tiwi(Row)`
  items-stretch
`;

const Item = tiwi(Pressable)`
  flex
  flex-col
  items-center
  w-28
  p-2
  gap-2
  rounded-window-card
  corner-continuous
  active:bg-fill-2
`;

// The same tile for a file that is not there yet: it takes no press.
const Arriving = tiwi(Column)`
  items-center
  w-28
  p-2
  gap-2
  text-secondary
`;

const ItemName = tiwi.text`
  w-full
  text-xs
  text-center
  whitespace-normal
  line-clamp-2
  truncate-middle
`;

const ArrivingName = tiwi.text`
  w-full
  text-xs
  text-center
  truncate
`;

// As high as a line of the names.
const Progress = tiwi(Row)`
  items-center
  h-4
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

//
// Component.
//

export const DockFolderPanel: FC<DockFolderPanelProps> = props => {
  const { folder, anchor, material, testID, onClose } = props;
  const { count, download, items } = folder;
  const isPreview = useInPreview();

  const tiles = items.map(item => (
    <Item key={item.id} label={item.name} testID={`${testID}-${item.id}`} onPress={onClose}>
      <FileThumb kind={item.kind} scene={item.scene} />
      <ItemName>{item.name}</ItemName>
    </Item>
  ));
  if (download) {
    tiles.unshift(
      <Arriving key="download" testID={`${testID}-download`}>
        <FileThumb kind={download.kind} scene={undefined} />
        <Column>
          <ArrivingName>{download.name}</ArrivingName>
          <Progress><Track role="none" style={{ w: NAME_W }}><Done role="none" style={{ w: NAME_W * download.share }} /></Track></Progress>
        </Column>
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
          <Column>{lines.map((line, i) => <Line key={i}>{line}</Line>)}</Column>
        </CutTextTooltip>
      </OnMaterial.Provider>
    </Surface>
  );
};
