import { useRef, type FC } from "react";
import { SelectAll, useCommand, useCommandHandler } from "@rouge-kit/commands";
import {
  Button, ContextMenu, EmptyState, Table, type ContextMenuProps, type MenuEntry, type TableColumn,
} from "@rouge-kit/components";
import { folderX, searchX, trash } from "@rouge-kit/icons";
import { formatSize, plural, t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { DeleteImmediately, EmptyTrash, PutBack } from "./commands.ts";
import { fileIcon } from "./fileIcon.ts";
import { FILE_COLUMNS, fileDate } from "./filesTable.tsx";
import { keyLabel, type DiscardedItem, type TrashController } from "./useTrash.ts";

//
// Constants.
//

const COLUMNS: readonly TableColumn<DiscardedItem>[] = [
  { ...FILE_COLUMNS[0], icon: fileIcon, isSortable: false, flex: 2 },
  {
    id: "folder", title: t`Original Folder`, cut: "middle",
    value: item => item.folder === undefined ? t.string`Unknown`
      : item.folder ? item.folder.split("/").map(keyLabel).join("/") : t.string`Files`,
  },
  {
    id: "date", title: t`Date Trashed`, width: 140,
    value: item => item.trashedAt === undefined ? t.string`Unknown` : fileDate(item.trashedAt),
  },
  {
    id: "size", title: t`Size`, width: 79, isNumeric: true,
    value: item => item.size === undefined ? t.string`—` : formatSize(item.size),
  },
];
const rowKey = (item: DiscardedItem) => item.id;

//
// Props.
//

interface TrashTableProps {
  readonly rows: readonly DiscardedItem[];
  readonly selected: readonly DiscardedItem[];
  readonly status: TrashController["status"];
  readonly isSearching: boolean;
  readonly isBusy: boolean;
  /** Rows are being selected by dragging: nothing is brought into view under the pointer. */
  readonly isSweeping: boolean;
  readonly hasListFocus: boolean;
  /** False just after the window came here: Put Back's key is Move to Trash's elsewhere. */
  readonly isPlaceSettled: boolean;
  readonly testID: string;
  /** `isFinal` is false while a drag over the rows goes on. */
  readonly onSelect: (keys: string[], isFinal?: boolean) => void;
  readonly onPutBack: (items: readonly DiscardedItem[]) => void;
  readonly onDelete: (items: readonly DiscardedItem[]) => void;
  /** Absent while the window's Empty Trash button is off. It asks before it removes. */
  readonly onEmpty: (() => void) | undefined;
  readonly onRetry: () => void;
  /** The menu already open, for a picture of it. */
  readonly defaultAt?: ContextMenuProps["defaultAt"];
  readonly defaultRows?: ContextMenuProps["defaultRows"];
}

//
// Style.
//

const Note = tiwi.text`
  px-3
  py-2
  text-sm
  text-secondary
  whitespace-normal
`;

const isPlaced = (item: DiscardedItem) => item.folder !== undefined;

//
// Component.
//

export const TrashTable: FC<TrashTableProps> = props => {
  const {
    rows, selected, status, isSearching, isBusy, isSweeping, hasListFocus, isPlaceSettled, testID, onSelect, onPutBack, onDelete, onEmpty, onRetry,
    defaultAt, defaultRows,
  } = props;
  // Put Back is for a selection that can all go back.
  const canPutBack = (items: readonly DiscardedItem[]) => !isBusy && items.length > 0 && items.every(isPlaced);
  // Only the list itself takes the key: a search field keeps it for its text.
  useCommandHandler(DeleteImmediately, () => onDelete(selected), { isEnabled: hasListFocus && !isBusy && selected.length > 0 });
  useCommandHandler(PutBack, () => onPutBack(selected), { isEnabled: hasListFocus && isPlaceSettled && canPutBack(selected) });
  useCommandHandler(SelectAll, () => onSelect(rows.map(rowKey)), { isEnabled: !isBusy && rows.length > 0 });
  useCommandHandler(EmptyTrash, () => onEmpty?.(), { isEnabled: hasListFocus && !!onEmpty });
  const remove = useCommand(DeleteImmediately);
  // A menu acts on what it was opened for: by the choice, another item can have taken a name (D517).
  const opened = useRef<ReadonlyMap<string, Uint8Array | undefined>>(undefined);
  const isAsOpened = ({ id, identity }: DiscardedItem) => {
    if (!opened.current) return true;
    const had = opened.current.get(id);
    return opened.current.has(id) && Buffer.from(had ?? []).equals(identity ?? new Uint8Array());
  };
  // The menu's rows: the selection for a press on one of it, else the pressed row alone.
  const targets = (keys: readonly string[]) => rows.filter(item => keys.includes(item.id) && isAsOpened(item));
  const unplaced = selected.filter(item => !isPlaced(item)).length;
  const partial = selected.filter(item => item.isPartial).length;

  return (
    <ContextMenu
      label={t`Trash Actions`}
      entries={keys => {
        const items = targets(keys);
        if (!items.length) {
          return [];
        }
        const entries: MenuEntry[] = [
          { value: "putBack", label: t`Put Back`, isDisabled: !canPutBack(items) },
          { separator: true },
          { value: "delete", label: remove.title, shortcut: remove.shortcut, isDisabled: isBusy, isDestructive: true },
        ];
        return entries;
      }}
      shouldFill
      defaultAt={defaultAt}
      defaultRows={defaultRows}
      testID={`${testID}-context`}
      onAction={(value, keys) => {
        const items = targets(keys);
        if (value === "putBack" && canPutBack(items)) {
          onPutBack(items);
        } else if (value === "delete" && items.length) {
          onDelete(items);
        }
      }}
      onOpenChange={isOpen => {
        opened.current = isOpen ? new Map(rows.map(item => [item.id, item.identity])) : undefined;
      }}
    >
      <Table
        label={t`Trash`}
        rows={rows}
        rowKey={rowKey}
        columns={COLUMNS}
        selected={selected.map(rowKey)}
        emptyContent={
          <EmptyState
            title={status === "unavailable" ? t`Trash Unavailable`
              : status === "failed" ? t`Can’t Open Trash`
              : isSearching ? t`No Matching Items` : t`Trash Is Empty`}
            description={status === "unavailable"
              ? t`Files can’t access Trash for this account. Try signing out and back in.` : undefined}
            icon={status === "unavailable" || status === "failed" ? folderX : isSearching ? searchX : trash}
            isLoading={status === "loading"}
            testID={`${testID}-empty`}
          >
            {status === "failed" ? (
              <Button variant="primary" testID={`${testID}-retry`} onPress={onRetry}><Tr>Retry</Tr></Button>
            ) : undefined}
          </EmptyState>
        }
        shouldBounce
        shouldAutoFocus
        reveal={selected.length === 1 && !isSweeping ? selected[0].id : undefined}
        testID={testID}
        onSelectionChange={onSelect}
      />
      {unplaced > 0 && (
        <Note role="status">
          {selected.length === 1
            ? t`Files can’t put this item back because its original folder is unknown.`
            : t`${plural(unplaced, {
              one: "Can’t put these back: # has an unknown original folder.",
              other: "Can’t put these back: # have unknown original folders.",
            })}`}
        </Note>
      )}
      {partial > 0 && (
        <Note role="status">
          {selected.length === 1
            ? t`Some of its contents may be missing. Deleting it was interrupted.`
            : t`${plural(partial, {
              one: "# folder may be missing contents. Deleting it was interrupted.",
              other: "# folders may be missing contents. Deleting them was interrupted.",
            })}`}
        </Note>
      )}
    </ContextMenu>
  );
};
