import type { FC } from "react";
import { SelectAll, useCommandHandler } from "@rouge-kit/commands";
import { Table, type TableColumn, type TableSort } from "@rouge-kit/components";
import { archive, file, fileText, folder, image } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { Open } from "./commands.ts";
import type { FolderEntry } from "./folderCache.ts";

//
// Constants.
//

const rowKey = (entry: FolderEntry) => entry.name;
const isOpenable = (entry: FolderEntry) => entry.kind === "directory";

const COLUMNS: readonly TableColumn<FolderEntry>[] = [
  {
    id: "name", title: t`Name`, value: entry => entry.label ?? entry.name, isSortable: true,
    isIconFilled: true,
    iconTone: entry => entry.kind === "directory" ? "accent" : "secondary",
    icon: entry => {
      if (entry.kind === "directory") {
        return folder;
      }
      if (entry.kind !== "file") {
        return file;
      }
      if (/\.(png|jpe?g|webp|gif)$/i.test(entry.label ?? entry.name)) {
        return image;
      }
      if (/\.(zip|gz|tar)$/i.test(entry.label ?? entry.name)) {
        return archive;
      }
      return /\.(pdf|txt|md)$/i.test(entry.label ?? entry.name) ? fileText : file;
    },
  },
  {
    id: "kind", title: t`Kind`, width: 160,
    value: entry => {
      switch (entry.kind) {
        case "directory": return t.string`Folder`;
        case "symlink": return t.string`Symbolic link`;
        case "file": return t.string`File`;
        case "other": return t.string`Other`;
      }
    },
  },
];

//
// Props.
//

export interface FilesTableProps {
  readonly path: string;
  readonly title: Text;
  readonly rows: readonly FolderEntry[];
  readonly selected: readonly string[];
  readonly sort: TableSort;
  readonly emptyText: Text;
  readonly testID: string;
  readonly onSelect: (keys: string[]) => void;
  readonly onSort: (sort: TableSort) => void;
  readonly onOpen: (name: string) => void;
}

//
// Component.
//

export const FilesTable: FC<FilesTableProps> = props => {
  const { path, title, rows, selected, sort, emptyText, testID, onSelect, onSort, onOpen } = props;
  const canOpen = (keys: readonly string[]) =>
    keys.length === 1 && rows.some(row => row.name === keys[0] && isOpenable(row));
  useCommandHandler(Open, () => onOpen(selected[0]), { isEnabled: canOpen(selected) });
  useCommandHandler(SelectAll, () => onSelect(rows.map(rowKey)), { isEnabled: rows.length > 0 });

  return (
    <Table
      label={title}
      rows={rows}
      rowKey={rowKey}
      columns={COLUMNS}
      isOpenable={isOpenable}
      selected={selected}
      sort={sort}
      rowHeight={26}
      emptyText={emptyText}
      shouldBounce
      shouldAutoFocus
      reveal={selected.length === 1 ? selected[0] : undefined}
      contentKey={path}
      testID={testID}
      onSelectionChange={onSelect}
      onSort={onSort}
      onOpen={keys => {
        if (canOpen(keys)) {
          onOpen(keys[0]);
        }
      }}
    />
  );
};
