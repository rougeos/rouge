// A folder in the dock (T774): its icon, what a press opens over it, and its menu. A press opens large
// icons in a card, or a standard menu of the newest files (the owner, 2026-12-28: "The list view is good:
// using a standard menu is the right call."); which of the two is chosen in the folder's own menu.
import { useEffect, useState, useSyncExternalStore, type FC } from "react";
import { drawnIcons, FolderIcon } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { useDisplayScale, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { THUMB } from "./dockFileThumb.tsx";
import { DockFolderCard } from "./dockFolderCard.tsx";
import type { DockMetrics } from "./dockGeometry.ts";
import { DockItem } from "./dockItem.tsx";
import { folderList, folderMenu, ITEM_VALUE } from "./dockMenus.ts";
import { labelOf, type ShownFolder } from "./folderContents.ts";
import type { FolderView } from "./tables.ts";
import type { DockFolder } from "./useDockFolders.ts";

//
// Constants.
//

/** The drawn icons keep a margin in their picture: the tile is 832 of 1024, and fills the dock's. */
const DRAWN = 1024 / 832;

const NEVER = () => () => {};

//
// Props.
//

interface DockFolderItemProps {
  readonly folder: DockFolder;
  readonly start: number;
  readonly metrics: DockMetrics;
  /** Where its middle is on the screen, and the bar it is in: for its card's place. */
  readonly middle: number;
  readonly bar: { readonly key: string; readonly width: number; readonly screenWidth: number };
  readonly testID: string;
  /** Previews only: its card open. */
  readonly isInitiallyOpen?: boolean;
  readonly onOpenItem: (name: string | Uint8Array) => void;
  readonly onOpenFolder: () => void;
  readonly onView: (view: FolderView) => void;
  readonly onRemove: () => void;
}

//
// Style.
//

const Picture = tiwi.view`
  absolute
`;

//
// Component.
//

export const DockFolderItem: FC<DockFolderItemProps> = props => {
  const { folder, start, metrics, middle, bar, testID, isInitiallyOpen = false, onOpenItem, onOpenFolder, onView, onRemove } = props;
  const [isCardOpen, setIsCardOpen] = useState(isInitiallyOpen);
  const { view, contents } = folder;
  const isList = view === "list";
  const now = useSyncExternalStore(isList ? contents.subscribe : NEVER, contents.now);
  // While the menu is open its lines stay: one that moved would be pressed for another.
  const [held, setHeld] = useState<ShownFolder<DecodedImage> | undefined>(undefined);
  const listed = held ?? now;

  const side = Math.ceil(THUMB * useDisplayScale());
  useEffect(() => contents.setSide(side), [contents, side]);
  useEffect(() => contents.setIsOpen(isCardOpen), [contents, isCardOpen]);

  const name = nameOf(folder);
  const drawn = metrics.tile * DRAWN, margin = (metrics.tile - drawn) / 2;

  const pick = (value: string) => {
    if (value === "files") {
      onOpenFolder();
    } else if (value === "remove") {
      onRemove();
    } else if (value === "grid" || value === "list") {
      onView(value);
    }
  };

  const pickListed = (value: string) => {
    const item = listed.kind === "read" ? listed.items.find(({ id }) => value === `${ITEM_VALUE}${id}`) : undefined;
    if (item) {
      onOpenItem(item.name);
    } else if (value === "files") {
      onOpenFolder();
    }
  };

  const close = (then?: () => void) => {
    setIsCardOpen(false);
    then?.();
  };

  return (
    <>
      <DockItem
        start={start}
        metrics={metrics}
        label={name}
        menu={folderMenu(view)}
        contents={isList ? folderList(listed, kind => drawnIcons[kind ?? "file"]) : undefined}
        isOpen={isCardOpen}
        testID={testID}
        onPress={() => setIsCardOpen(true)}
        onMenu={pick}
        onContents={pickListed}
        onContentsOpen={isOpen => setHeld(isOpen ? contents.now() : undefined)}
      >
        <Picture role="none" style={{ abs: [margin, margin] }}><FolderIcon kind={"word" in folder ? folder.word : undefined} size={drawn} /></Picture>
      </DockItem>
      {isCardOpen ? (
        <DockFolderCard
          name={name}
          contents={contents}
          anchor={`${testID}-place`}
          middle={middle}
          bar={bar}
          testID={`${testID}-card`}
          onOpenItem={item => close(() => onOpenItem(item))}
          onOpenFolder={() => close(onOpenFolder)}
          onClose={() => close()}
        />
      ) : null}
    </>
  );
};

function nameOf(folder: DockFolder): Text {
  if (!("word" in folder)) {
    const { path } = folder.place;
    return labelOf(path.subarray(path.lastIndexOf("/") + 1));
  }
  switch (folder.word) {
    case "documents":
      return t`Documents`;
    case "downloads":
      return t`Downloads`;
    case "projects":
      return t`Projects`;
  }
}
