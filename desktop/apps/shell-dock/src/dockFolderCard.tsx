// A folder open above the dock (T774, T780): what is in it as large icons, the newest first, on the
// dock's own material, with a window's corners. A press on an item opens it; the folder itself opens
// from the first line, which is a Files window's own: the title with the count under it, and a button of
// a toolbar's size.
//
// It is as wide as its files, two at least and four at most, and a single file stands in its middle
// (owner, 2026-12-28: "Let's do 2 item width as minimum, but with the single item centered").
//
// Under it one measure, 16: from the edge to the names, between two names, and from a name to the
// picture under it. Half of it is the card's and half a tile's own, so that a pressed tile's fill
// stands 8 inside the edge and its corners share their center with the card's, as a window's content
// card does. More than three lines scroll: the pictures of the fourth show, fading, so that it is seen
// that there is more.
//
// It has the keyboard while it is open, however it was opened. Return and Space press what has it: Open
// Folder is the card's default button, and an item takes Return itself.
import { useSyncExternalStore, type FC } from "react";
import { Button, Column, CutTextTooltip, Popover, Pressable, Row, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { t, Tr, type Text } from "@rouge-kit/intl";
import type { DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { DockFileThumb } from "./dockFileThumb.tsx";
import { EDGE } from "./dockGeometry.ts";
import { folderNote, itemCount } from "./dockMenus.ts";
import type { FolderContents } from "./folderContents.ts";

//
// Constants.
//

const COLUMNS = 4;

/** As wide as the header of that many columns, below, with the card's own hairline at each side. */
const WIDTHS = { two: 242, three: 354, four: 466 } as const;

/** What an item takes beside Space, which presses it as any control. */
const KEYS = ["Enter"];

//
// Props.
//

interface DockFolderCardProps {
  readonly name: Text;
  readonly contents: FolderContents<DecodedImage>;
  /** The key of the element that it opens over. */
  readonly anchor: string;
  /** Where that element's middle is on the screen, from its start edge. */
  readonly middle: number;
  /** The Dock's own bar: its key, and its place on the screen, which is in the middle of it. */
  readonly bar: { readonly key: string; readonly width: number; readonly screenWidth: number };
  readonly testID: string;
  readonly onOpenItem: (name: string | Uint8Array) => void;
  readonly onOpenFolder: () => void;
  readonly onClose: () => void;
}

//
// Style.
//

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
    centered: "justify-center",
  }}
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

const ItemName = tiwi.text`
  w-full
  text-xs
  text-center
  whitespace-normal
  line-clamp-2
  truncate-middle
`;

// As high as one line of items.
const Note = tiwi(Row)`
  items-center
  justify-center
  h-28
`;

const NoteText = tiwi.text`
  text-xs
  text-secondary-material
`;

//
// Component.
//

export const DockFolderCard: FC<DockFolderCardProps> = props => {
  const { name, contents, anchor, middle, bar, testID, onOpenItem, onOpenFolder, onClose } = props;
  const shown = useSyncExternalStore(contents.subscribe, contents.now);
  const items = shown.kind === "read" ? shown.items : [];
  const lines = Array.from({ length: Math.ceil(items.length / COLUMNS) }, (_, i) => items.slice(i * COLUMNS, (i + 1) * COLUMNS));
  const note = folderNote(shown);
  const columns = items.length >= COLUMNS ? "four" : items.length === 3 ? "three" : "two";
  // Over its folder, where it keeps the Dock's margin from the screen's sides. Else it ends with the bar,
  // on the folder's side, which keeps it; or, on a bar narrower than that takes, it is in the middle.
  const width = WIDTHS[columns];
  const isOver = middle - width / 2 >= EDGE && middle + width / 2 <= bar.screenWidth - EDGE;
  const isWithinBar = (bar.screenWidth + bar.width) / 2 - width >= EDGE;
  const align = isOver || !isWithinBar ? "center" : middle > bar.screenWidth / 2 ? "end" : "start";

  return (
    <Popover label={name} anchor={isOver ? anchor : bar.key} opener={anchor} side="top" align={align} isPanel testID={testID} onClose={onClose}>
      <Header $columns={columns}>
        <Toolbar label={name}>
          <ToolbarTitle title={name} subtitle={shown.kind === "read" ? itemCount(shown.count) : undefined} testID={`${testID}-title`} />
          <ToolbarSpace />
          <Button variant="light" isDefault testID={`${testID}-files`} onPress={onOpenFolder}><Tr>Open Folder</Tr></Button>
        </Toolbar>
      </Header>
      {note ? <Note><NoteText testID={`${testID}-note`}>{note}</NoteText></Note> : (
        <CutTextTooltip isEnabled testID={`${testID}-names`}>
          <Scroller aria-label={t`Newest items`} testID={`${testID}-scroller`}>
            <Column>
              {lines.map((line, i) => (
                <Line key={i} $centered={items.length === 1}>
                  {line.map(item => (
                    <Item key={item.id} label={item.label} testID={`${testID}-item-${item.id}`} keys={KEYS} onKeyDown={() => onOpenItem(item.name)} onPress={() => onOpenItem(item.name)}>
                      <DockFileThumb item={item} />
                      <ItemName>{item.label}</ItemName>
                    </Item>
                  ))}
                </Line>
              ))}
            </Column>
          </Scroller>
        </CutTextTooltip>
      )}
    </Popover>
  );
};
