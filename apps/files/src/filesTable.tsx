import { useContext, useMemo, type FC, type ReactNode } from "react";
import { SelectAll, useCommandHandler } from "@rouge-kit/commands";
import { Table, type TableColumn, type TableEdit, type TableSort } from "@rouge-kit/components";
import { currentLanguage, formatSize, languageTag, t, type Text } from "@rouge-kit/intl";
import { useDisplayScale, type Offer } from "@rouge-kit/react";
import { Open } from "./commands.ts";
import { fileIcon, type FolderSigns } from "./fileIcon.ts";
import { suffix } from "./fileKinds.ts";
import type { EntryDetails, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { shortenedRows } from "./folderRows.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { useVisibleDetails } from "./useVisibleDetails.ts";
import { useVisiblePictures } from "./useVisiblePictures.ts";

//
// Constants.
//

// A date in the app's language as it is now: one formatter for each language, made when first asked.
const dates = (options: Intl.DateTimeFormatOptions) => {
  const made = new Map<string, Intl.DateTimeFormat>();
  return {
    format(date: Date) {
      const language = languageTag(currentLanguage());
      const formatter = made.get(language) ?? new Intl.DateTimeFormat(language, options);
      made.set(language, formatter);
      return formatter.format(date);
    },
  };
};
const MODIFIED = dates({ month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
const OTHER_YEAR = dates({ dateStyle: "medium" });

interface ListEntry extends FolderEntry {
  readonly details?: EntryDetails | "unknown" | "busy";
}

const rowKey = (entry: FolderEntry) => entry.name;
const isFolder = (entry: FolderEntry) => entry.kind === "directory";
const isFolderOrFile = (entry: FolderEntry) => entry.kind === "directory" || entry.kind === "file";
const cannotOpen = () => false;

export function fileDate(milliseconds: number) {
  const date = new Date(milliseconds);
  if (!Number.isFinite(date.getTime())) return t.string`Unknown`;
  return date.getFullYear() === new Date().getFullYear() ? MODIFIED.format(date) : OTHER_YEAR.format(date);
}

export const FILE_COLUMNS = [
  {
    id: "name", title: t`Name`, value: entry => entry.label ?? entry.name, isSortable: true,
    cut: "middle",
  },
  {
    id: "modified", title: t`Modified`, width: 123, isSortable: true,
    value: entry => {
      if (!entry.details) return "";
      if (entry.details === "busy") return t.string`…`;
      if (entry.details === "unknown") return t.string`Unknown`;
      return fileDate(Number(entry.details.mtimeNs / 1_000_000n));
    },
  },
  {
    id: "size", title: t`Size`, width: 79, isNumeric: true, isSortable: true,
    value: entry => {
      if (entry.kind !== "file") return t.string`—`;
      if (!entry.details) return "";
      if (entry.details === "busy") return t.string`…`;
      if (entry.details === "unknown" || entry.details.size === undefined) return t.string`Unknown`;
      return formatSize(Number(entry.details.size));
    },
  },
  {
    id: "kind", title: t`Kind`, width: 82,
    value: entry => {
      switch (entry.kind) {
        case "directory": return t.string`Folder`;
        case "symlink": return t.string`Symbolic link`;
        case "file":
          switch (suffix(entry.name)) {
            case "pdf": return t.string`PDF`;
            case "jpg":
            case "jpeg": return t.string`JPEG`;
            case "zip": return t.string`ZIP`;
            case "md": return t.string`Markdown`;
            case "txt": return t.string`Text`;
            case "gpx": return t.string`GPX`;
            case "csv": return t.string`CSV`;
            case "png": return t.string`PNG`;
            case "avif": return t.string`AVIF`;
            case "svg": return t.string`SVG`;
            case "webp": return t.string`WebP`;
            case "gif": return t.string`GIF`;
            default: return t.string({ context: "file kind", note: "Regular file in the Kind column." })`File`;
          }
        case "other": return t.string`Other`;
      }
    },
  },
] as const satisfies readonly TableColumn<ListEntry>[];

//
// Props.
//

export interface FilesTableProps {
  readonly path: string;
  readonly contentKey?: string;
  readonly title: Text;
  readonly snapshot: FolderSnapshot | undefined;
  readonly rows: readonly FolderEntry[];
  readonly details: ReadonlyMap<string, EntryDetails | undefined> | undefined;
  readonly byName: ReadonlyMap<string, FolderEntry>;
  readonly selected: readonly string[];
  /** The row to bring into view when several are selected. */
  readonly reveal?: string;
  readonly sort: TableSort;
  readonly edit?: TableEdit;
  readonly isBusy?: boolean;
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
  readonly onSort: (sort: TableSort) => void;
  readonly onOpen: (keys: readonly string[]) => void;
}

//
// Component.
//

export const FilesTable: FC<FilesTableProps> = props => {
  const {
    path, contentKey, title, snapshot, rows, details, byName, selected, reveal, sort, edit, isBusy, isSweeping,
    hasFileOpening, signs, canOpenSelection, offer, emptyContent, testID, onSelect, onSort, onOpen,
  } = props;
  const cache = useContext(FolderCacheContext);
  const pixels = Math.ceil(16 * useDisplayScale());
  const { picture, onRowsInView } = useVisiblePictures(cache, {
    snapshot, size: { width: pixels, height: pixels },
  }, path, byName);
  const visible = useVisibleDetails(cache, path, details ? undefined : snapshot, byName);
  const values = details ?? visible.details;
  const shortened = shortenedRows(snapshot);
  // Table caches cell text by row identity. Keep the original row for
  // thumbnail ownership and distinguish a missed lookup from one in flight.
  const measured = useMemo(() => {
    const result = new Map<string, ListEntry>();
    for (const [name, value] of values) {
      const row = byName.get(name);
      if (row) result.set(name, { ...(shortened?.get(name) ?? row), details: value ?? "unknown" });
    }
    return result;
  }, [values, byName, shortened]);
  // Reversing a complete reading keeps the rows and their formatted cells.
  const displayed = useMemo(() => measured.size || shortened?.size
    ? rows.map(row => measured.get(row.name) ?? shortened?.get(row.name) ?? row)
    : rows, [rows, measured, shortened]);
  const columns = useMemo(() => [
    { ...FILE_COLUMNS[0], icon: (row: ListEntry) => fileIcon(row, signs, path), picture: (row: ListEntry) => picture(byName.get(row.name) ?? row) },
    FILE_COLUMNS[1], FILE_COLUMNS[2], FILE_COLUMNS[3],
  ], [picture, byName, signs, path]);
  const canAct = !edit && !isBusy;
  const isOpenable = hasFileOpening ? isFolderOrFile : isFolder;
  const canOpen = (keys: readonly string[]) => canAct && (keys.length === 1
    ? rows.some(row => row.name === keys[0] && isOpenable(row))
    : canOpenSelection && keys.length > 1);
  useCommandHandler(Open, () => onOpen(selected), { isEnabled: canOpen(selected) });
  useCommandHandler(SelectAll, () => onSelect(rows.map(rowKey)), { isEnabled: canAct && rows.length > 0 });

  return (
    <Table
      label={title}
      rows={displayed}
      rowKey={rowKey}
      columns={columns}
      isOpenable={canAct ? isOpenable : cannotOpen}
      selected={selected}
      sort={sort}
      edit={edit}
      offer={offer}
      emptyContent={emptyContent}
      shouldBounce
      shouldAutoFocus
      reveal={reveal ?? (selected.length === 1 && !isSweeping ? selected[0] : undefined)}
      contentKey={`${sort.column}/${sort.direction}/${contentKey ?? path}`}
      testID={testID}
      onRowsInView={keys => {
        onRowsInView(keys);
        visible.onRowsInView(keys);
      }}
      onSelectionChange={onSelect}
      onSort={onSort}
      onOpen={keys => {
        if (canOpen(keys)) {
          onOpen(keys);
        }
      }}
    />
  );
};
