import type { FC } from "react";
import { useCommand, useCommandHandler } from "@rouge-kit/commands";
import { Button, ContextMenu, EmptyState, Table, type MenuEntry, type TableColumn } from "@rouge-kit/components";
import { folderX, searchX, trash } from "@rouge-kit/icons";
import { formatSize, t, Tr } from "@rouge-kit/intl";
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
  readonly selected: DiscardedItem | undefined;
  readonly status: TrashController["status"];
  readonly isSearching: boolean;
  readonly isBusy: boolean;
  readonly hasListFocus: boolean;
  /** False just after the window came here: Put Back's key is Move to Trash's elsewhere. */
  readonly isPlaceSettled: boolean;
  readonly testID: string;
  readonly onSelect: (keys: string[]) => void;
  readonly onPutBack: (item: DiscardedItem) => void;
  readonly onDelete: (item: DiscardedItem) => void;
  /** Absent while the window's Empty Trash button is off. It asks before it removes. */
  readonly onEmpty: (() => void) | undefined;
  readonly onRetry: () => void;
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

//
// Component.
//

export const TrashTable: FC<TrashTableProps> = props => {
  const {
    rows, selected, status, isSearching, isBusy, hasListFocus, isPlaceSettled, testID, onSelect, onPutBack, onDelete, onEmpty, onRetry,
  } = props;
  // Only the list itself takes the key: a search field keeps it for its text.
  useCommandHandler(DeleteImmediately, () => {
    if (selected) {
      onDelete(selected);
    }
  }, { isEnabled: hasListFocus && !isBusy && !!selected });
  useCommandHandler(PutBack, () => {
    if (selected) {
      onPutBack(selected);
    }
  }, { isEnabled: hasListFocus && isPlaceSettled && !isBusy && selected?.folder !== undefined });
  useCommandHandler(EmptyTrash, () => onEmpty?.(), { isEnabled: hasListFocus && !!onEmpty });
  const remove = useCommand(DeleteImmediately);
  const target = (keys: readonly string[]) => keys.length === 1 ? rows.find(item => item.id === keys[0]) : undefined;

  return (
    <ContextMenu
      label={t`Trash Actions`}
      entries={keys => {
        const item = target(keys);
        if (!item) {
          return [];
        }
        const entries: MenuEntry[] = [
          { value: "putBack", label: t`Put Back`, isDisabled: isBusy || item.folder === undefined },
          { separator: true },
          { value: "delete", label: remove.title, shortcut: remove.shortcut, isDisabled: isBusy, isDestructive: true },
        ];
        return entries;
      }}
      shouldFill
      testID={`${testID}-context`}
      onAction={(value, keys) => {
        const item = target(keys);
        if (value === "putBack" && item?.folder !== undefined) {
          onPutBack(item);
        } else if (value === "delete" && item) {
          onDelete(item);
        }
      }}
    >
      <Table
        label={t`Trash`}
        rows={rows}
        rowKey={rowKey}
        columns={COLUMNS}
        selectionMode="single"
        selected={selected ? [selected.id] : []}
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
        reveal={selected?.id}
        testID={testID}
        onSelectionChange={onSelect}
      />
      {selected && selected.folder === undefined && (
        <Note role="status">
          <Tr>Files can’t put this item back because its original folder is unknown.</Tr>
        </Note>
      )}
      {selected?.isPartial && (
        <Note role="status">
          <Tr>Some of its contents may be missing. Deleting it was interrupted.</Tr>
        </Note>
      )}
    </ContextMenu>
  );
};
