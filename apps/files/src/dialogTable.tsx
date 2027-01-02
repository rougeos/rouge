import { useMemo, type FC } from "react";
import { SelectAll, useCommandHandler } from "@rouge-kit/commands";
import { Table, type TableColumn, type TableSort } from "@rouge-kit/components";
import { t, type Text, useLocale } from "@rouge-kit/intl";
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
  readonly readOnlyFiles: ReadonlySet<string> | undefined;
  readonly selected: readonly string[];
  readonly previewName?: string;
  readonly direction: TableSort["direction"];
  readonly emptyText: Text;
  readonly allowsSeveral: boolean;
  readonly picksFolders?: boolean;
  readonly canOpen: boolean;
  /** Rows are being selected by dragging: nothing is brought into view under the pointer. */
  readonly isSweeping: boolean;
  readonly testID: string;
  readonly isDisabled: (row: FolderEntry) => boolean;
  readonly picture: (row: FolderEntry) => DecodedImage | undefined;
  readonly onRowsInView: (keys: readonly string[]) => void;
  /** `isFinal` is false while a drag over the rows goes on. */
  readonly onSelect: (keys: string[], isFinal?: boolean) => void;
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
    title, contentKey, rows, readOnlyFiles, selected, previewName, direction, emptyText, allowsSeveral, picksFolders, canOpen, isSweeping, testID,
    isDisabled, picture, onRowsInView, onSelect, onSelectAll, onOrder, onStepPreview, onOpen,
  } = props;
  const { language } = useLocale();
  // Table caches text by row identity. Give marked rows a new identity
  // while keeping their original for the thumbnail reader.
  const displayed = useMemo(() => readOnlyFiles?.size
    ? rows.map(row => readOnlyFiles.has(row.name) ? { ...row, original: row } : row)
    : rows, [rows, readOnlyFiles]);
  const columns = useMemo(() => {
    const result: TableColumn<FolderEntry & { readonly original?: FolderEntry }>[] = [
      {
        ...FILE_COLUMNS[0], icon: fileGlyph, isIconFilled: true,
        iconTone: row => row.kind === "directory" ? "accent" : "secondary",
        picture: row => picture(row.original ?? row),
      },
      { ...FILE_COLUMNS[3], width: 160 },
    ];
    if (readOnlyFiles?.size && rows.some(row => readOnlyFiles.has(row.name))) {
      result.push({
        id: "read-only", title: t`Read Only`, width: 100,
        value: row => readOnlyFiles.has(row.name) ? t.string`Read Only` : "",
      });
    }
    return result;
  }, [picture, rows, readOnlyFiles, language]);
  const sort = useMemo<TableSort>(() => ({ column: "name", direction }), [direction]);
  useCommandHandler(Open, () => onOpen(selected), { isEnabled: canOpen });
  useCommandHandler(SelectAll, onSelectAll, {
    isEnabled: allowsSeveral && rows.some(row => row.kind === (picksFolders ? "directory" : "file")),
  });

  return (
    <Table
      key={columns.length}
      label={title}
      rows={displayed}
      rowKey={rowKey}
      columns={columns}
      selectionMode={allowsSeveral ? "multiple" : "single"}
      isDisabled={isDisabled}
      selected={selected}
      sort={sort}
      emptyText={emptyText}
      shouldBounce
      shouldAutoFocus
      reveal={selected.length === 1 && !isSweeping ? selected[0] : previewName}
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
