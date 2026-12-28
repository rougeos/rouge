import { useMemo, type FC } from "react";
import { SelectAll, useCommandHandler } from "@rouge-kit/commands";
import { Table, type TableColumn, type TableSort } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import type { DecodedImage } from "@rouge-kit/react";
import { Open } from "./commands.ts";
import { fileGlyph } from "./fileIcon.ts";
import { FILE_COLUMNS } from "./filesTable.tsx";
import type { FolderEntry } from "./folderCache.ts";

//
// Constants.
//

const rowKey = (row: FolderEntry) => row.name;

//
// Props.
//

interface DialogTableProps {
  readonly title: Text;
  readonly contentKey?: string;
  readonly rows: readonly FolderEntry[];
  readonly selected: readonly string[];
  readonly previewName?: string;
  readonly direction: TableSort["direction"];
  readonly emptyText: Text;
  readonly allowsSeveral: boolean;
  readonly canOpen: boolean;
  readonly testID: string;
  readonly isDisabled: (row: FolderEntry) => boolean;
  readonly picture: (row: FolderEntry) => DecodedImage | undefined;
  readonly onRowsInView: (keys: readonly string[]) => void;
  readonly onSelect: (keys: readonly string[]) => void;
  readonly onSelectAll: () => void;
  readonly onOrder: (direction: TableSort["direction"]) => void;
  readonly onStepPreview: (by: -1 | 1) => void;
  readonly onOpen: (keys: readonly string[]) => void;
}

//
// Component.
//

export const DialogTable: FC<DialogTableProps> = props => {
  const {
    title, contentKey, rows, selected, previewName, direction, emptyText, allowsSeveral, canOpen, testID,
    isDisabled, picture, onRowsInView, onSelect, onSelectAll, onOrder, onStepPreview, onOpen,
  } = props;
  const columns = useMemo<TableColumn<FolderEntry>[]>(() => [
    {
      ...FILE_COLUMNS[0], icon: fileGlyph, isIconFilled: true,
      iconTone: row => row.kind === "directory" ? "accent" : "secondary",
      picture,
    },
    { ...FILE_COLUMNS[3], width: 160 },
  ], [picture]);
  const sort = useMemo<TableSort>(() => ({ column: "name", direction }), [direction]);
  useCommandHandler(Open, () => onOpen(selected), { isEnabled: canOpen });
  useCommandHandler(SelectAll, onSelectAll, { isEnabled: allowsSeveral && rows.some(row => row.kind === "file") });

  return (
    <Table
      label={title}
      rows={rows}
      rowKey={rowKey}
      columns={columns}
      selectionMode={allowsSeveral ? "multiple" : "single"}
      isDisabled={isDisabled}
      selected={selected}
      sort={sort}
      emptyText={emptyText}
      shouldBounce
      shouldAutoFocus
      reveal={selected.length === 1 ? selected[0] : previewName}
      contentKey={contentKey}
      testID={testID}
      onRowsInView={onRowsInView}
      onSelectionChange={onSelect}
      onSort={next => onOrder(next.direction)}
      onKeyDown={event => {
        // Plain arrows compare the selected files without dropping the set.
        if (previewName && !event.shift && !event.cmd && !event.ctrl && !event.alt
          && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
          onStepPreview(event.key === "ArrowUp" ? -1 : 1);
          return true;
        }
      }}
      onOpen={onOpen}
    />
  );
};
