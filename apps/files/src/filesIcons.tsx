import { useContext, type FC, type ReactNode } from "react";
import { SelectAll, useCommandHandler } from "@rouge-kit/commands";
import { IconGrid, type ItemEdit, type TableSort } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { useDisplayScale, type Offer } from "@rouge-kit/react";
import { Open } from "./commands.ts";
import { fileIcon, type FolderSigns } from "./fileIcon.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { useVisiblePictures } from "./useVisiblePictures.ts";

//
// Constants.
//

const ICON_SIZE = 96;
const itemKey = (entry: FolderEntry) => entry.name;
const itemTitle = (entry: FolderEntry) => entry.label ?? entry.name;
const isFolder = (entry: FolderEntry | undefined) => entry?.kind === "directory";
const isFolderOrFile = (entry: FolderEntry | undefined) => entry?.kind === "directory" || entry?.kind === "file";
const cannotOpen = () => false;

//
// Props.
//

export interface FilesIconsProps {
  readonly path: string;
  readonly contentKey?: string;
  readonly title: Text;
  readonly snapshot: FolderSnapshot | undefined;
  readonly rows: readonly FolderEntry[];
  readonly byName: ReadonlyMap<string, FolderEntry>;
  readonly selected: readonly string[];
  /** The row to bring into view when several are selected. */
  readonly reveal?: string;
  readonly sort: TableSort;
  readonly edit: ItemEdit | undefined;
  readonly isBusy: boolean;
  /** Rows are being selected by dragging: nothing is brought into view under the pointer. */
  readonly isSweeping: boolean;
  readonly hasFileOpening: boolean;
  readonly signs?: FolderSigns;
  readonly canOpenSelection: boolean;
  /** What a row carries out of the window. Only a folder of the account's own has it. */
  readonly offer: ((entry: FolderEntry) => Offer | undefined) | undefined;
  readonly emptyContent: ReactNode;
  readonly testID: string;
  /** `isFinal` is false while a drag over the rows goes on. */
  readonly onSelect: (keys: string[], isFinal?: boolean) => void;
  readonly onOpen: (keys: readonly string[]) => void;
}

//
// Component.
//

export const FilesIcons: FC<FilesIconsProps> = props => {
  const {
    path, contentKey, title, snapshot, rows, byName, selected, reveal, sort, edit, isBusy, isSweeping, hasFileOpening,
    signs, canOpenSelection, offer, emptyContent, testID, onSelect, onOpen,
  } = props;
  const cache = useContext(FolderCacheContext);
  const pixels = Math.ceil(ICON_SIZE * useDisplayScale());
  const { picture, onRowsInView } = useVisiblePictures(cache, {
    snapshot, size: { width: pixels, height: pixels },
  }, path, byName);
  const canAct = !edit && !isBusy;
  const openable = !canAct ? cannotOpen : hasFileOpening ? isFolderOrFile : isFolder;
  const canOpen = (keys: readonly string[]) => keys.length === 1
    ? openable(byName.get(keys[0]))
    : canAct && canOpenSelection && keys.length > 1;
  useCommandHandler(Open, () => onOpen(selected), { isEnabled: canOpen(selected) });
  useCommandHandler(SelectAll, () => onSelect(rows.map(itemKey)), { isEnabled: canAct && rows.length > 0 });

  return (
    <IconGrid
      label={title}
      items={rows}
      itemKey={itemKey}
      title={itemTitle}
      icon={entry => fileIcon(entry, signs, path)}
      picture={picture}
      isOpenable={openable}
      iconSize={ICON_SIZE}
      selected={selected}
      offer={offer}
      emptyContent={emptyContent}
      shouldAutoFocus
      reveal={reveal ?? (selected.length === 1 && !isSweeping ? selected[0] : undefined)}
      contentKey={`${sort.column}/${sort.direction}/${contentKey ?? path}`}
      edit={edit}
      testID={testID}
      onSelectionChange={isBusy ? undefined : onSelect}
      onOpen={keys => {
        if (canOpen(keys)) {
          onOpen(keys);
        }
      }}
      onItemsInView={onRowsInView}
    />
  );
};
