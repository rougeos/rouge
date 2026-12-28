// A pinned folder open above the dock (T774, T780): what is in it as large icons, the newest first, on
// the dock's own material, with a window's corners. A download under way is the first of them, with a
// bar in the place of its name's second line. A press on an item opens it; the folder itself opens from
// the first line, which is a Files window's own, taken from the library: the title with the count under
// it, and a button of a toolbar's size.
//
// It is as wide as its files, two at least and four at most (owner, 2026-12-28: "Let's go for "as wide
// as its files", with a min of two files"). How it holds a single file is being chosen: `single`.
//
// Under it one measure, 16: from the edge to the names, between two names, and from a name to the
// picture under it. Half of it is the card's and half a tile's own, so that a pressed tile's fill
// stands 8 inside the edge and its corners share their center with the card's, as a window's content
// card does. More than three lines scroll: the pictures of the fourth show, fading, so that it is seen
// that there is more.
//
// The library's popover is opaque, so the surface is here, with the popover's measures.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr } from "@rouge-kit/intl";
import { folderOpen } from "@rouge-kit/icons";
import { Button, Column, CutTextTooltip, IconButton, Pressable, ProgressBar, Row, Toolbar, ToolbarSpace, ToolbarTitle, Tooltip } from "@rouge-kit/components";
import { OnMaterial } from "../../../packages/components/src/material-context.ts";
import { useInPreview } from "../../../packages/components/src/preview.tsx";
import { itemCount, type PinnedFolder } from "./dock-apps.ts";
import type { SingleFile } from "./dock-choices.ts";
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
  /** The key of the element it opens above; drawn in its place in the page without one. */
  readonly anchor: string | undefined;
  /** How it holds a folder's only file. */
  readonly single: SingleFile;
  /** The dock's own paint. */
  readonly material: Record<string, unknown>;
  /** Previews only: scrolled to its last line. */
  readonly isAtEnd?: boolean;
  readonly testID: string;
  readonly onClose: () => void;
}

//
// Style.
//

const Surface = tiwi.view`
  flex
  flex-col
  overflow-hidden
  rounded-window
  corner-continuous
  text-primary
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
  enter-standard
  exit-standard
`;

// As wide as its tiles, and the card's own 8 on each side. The title starts where the names do; the
// button stands 10 from the card's top, from its end and from the list. The title is 1 higher and 1
// lower than the button, as in a window's bar.
const Header = tiwi(Row)`
  shrink-0
  h-12
  pl-4
  pr-2.5
  py-2.5

  ${{
    columns: {
      one: "w-[128px]",
      two: "w-[240px]",
      three: "w-[352px]",
      four: "w-[464px]",
    },
  }}
`;

// It ends in the card's own lower corners, so that its scroll bar keeps clear of them by itself. At its
// top there is no corner, and the bar goes up to its edge. It has room above its items too: a list fades
// 4 at rest, and a pressed tile's fill stands clear of that.
const Scroller = tiwi.scroll`
  max-h-[408px]
  p-2
  rounded-b-window
  corner-continuous
  scroll-bar-inset-t-0
  scroll-fade
`;

// As high as its longest name: the last line ends 16 from the edge too.
const Line = tiwi(Row)`
  items-stretch

  ${{
    isCentered: "justify-center",
  }}
`;

// The title's room beside an icon button: all that the button leaves.
const NarrowTitle = tiwi(Row)`
  grow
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
  text-secondary-material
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

// As high as one line of items.
const Empty = tiwi(Row)`
  items-center
  justify-center
  h-28
`;

const EmptyText = tiwi.text`
  text-xs
  text-secondary-material
`;

//
// Component.
//

export const DockFolderPanel: FC<DockFolderPanelProps> = props => {
  const { folder, anchor, single, material, isAtEnd, testID, onClose } = props;
  const { name, download, items } = folder;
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
        <Column style={{ w: NAME_W }}>
          <ArrivingName>{download.name}</ArrivingName>
          <Progress><ProgressBar label={download.name} value={download.share} /></Progress>
        </Column>
      </Arriving>,
    );
  }
  const lines = Array.from({ length: Math.ceil(tiles.length / COLUMNS) }, (_, i) => tiles.slice(i * COLUMNS, (i + 1) * COLUMNS));

  const isSingle = tiles.length === 1;
  const isNarrow = isSingle && single === "narrow";
  const columns = tiles.length >= COLUMNS ? "four" : tiles.length === 3 ? "three" : isNarrow ? "one" : "two";

  return (
    <Surface
      role="dialog"
      aria-label={name}
      overlay={anchor ? { anchor, side: "top", align: "center", gap: 4, modal: !isPreview } : undefined}
      style={material}
      testID={testID}
      onDismiss={anchor && !isPreview ? onClose : undefined}
    >
      <OnMaterial.Provider value>
        <Header $columns={columns}>
          {isNarrow ? (
            <Toolbar label={name}>
              <NarrowTitle><ToolbarTitle title={name} subtitle={itemCount(folder)} testID={`${testID}-title`} /></NarrowTitle>
              <Tooltip label={t`Open Folder`} testID={`${testID}-files-name`}>
                <IconButton label={t`Open Folder`} icon={folderOpen} testID={`${testID}-files`} onPress={onClose} />
              </Tooltip>
            </Toolbar>
          ) : (
            <Toolbar label={name}>
              <ToolbarTitle title={name} subtitle={itemCount(folder)} testID={`${testID}-title`} />
              <ToolbarSpace />
              <Button variant="light" testID={`${testID}-files`} onPress={onClose}><Tr>Open Folder</Tr></Button>
            </Toolbar>
          )}
        </Header>
        {lines.length > 0 ? (
          <CutTextTooltip isEnabled testID={`${testID}-names`}>
            <Scroller testID={`${testID}-scroller`} initialScroll={isAtEnd ? "end" : undefined}>
              <Column>{lines.map((line, i) => <Line key={i} $isCentered={isSingle && single === "center"}>{line}</Line>)}</Column>
            </Scroller>
          </CutTextTooltip>
        ) : (
          <Empty><EmptyText><Tr>This folder is empty</Tr></EmptyText></Empty>
        )}
      </OnMaterial.Provider>
    </Surface>
  );
};
