import { useContext, useMemo, type FC } from "react";
import { SelectAll, useCommandHandler } from "@rouge-kit/commands";
import { Table, type TableColumn, type TableSort } from "@rouge-kit/components";
import { archive, file, fileText, folder, image } from "@rouge-kit/icons";
import { currentLanguage, languageTag, t, type Text } from "@rouge-kit/intl";
import { useDisplayScale } from "@rouge-kit/react";
import { Open } from "./commands.ts";
import { isImageName, suffix } from "./fileKinds.ts";
import type { EntryDetails, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { useVisibleDetails } from "./useVisibleDetails.ts";
import { useVisiblePictures } from "./useVisiblePictures.ts";

//
// Constants.
//

const LOCALE = languageTag(currentLanguage());
const MODIFIED = new Intl.DateTimeFormat(LOCALE, { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
const OTHER_YEAR = new Intl.DateTimeFormat(LOCALE, { dateStyle: "medium" });
const SIZES = ["byte", "kilobyte", "megabyte", "gigabyte", "terabyte"].map(unit =>
  new Intl.NumberFormat(LOCALE, { style: "unit", unit, unitDisplay: unit === "byte" ? "long" : "short", maximumFractionDigits: 1 }));

interface ListEntry extends FolderEntry {
  readonly details?: EntryDetails | "unknown" | "busy";
}

const rowKey = (entry: FolderEntry) => entry.name;
const isOpenable = (entry: FolderEntry) => entry.kind === "directory";

const COLUMNS = [
  {
    id: "name", title: t`Name`, value: entry => entry.label ?? entry.name, isSortable: true,
    cut: "middle",
    isIconFilled: true,
    iconTone: entry => entry.kind === "directory" ? "accent" : "secondary",
    icon: entry => {
      if (entry.kind === "directory") {
        return folder;
      }
      if (entry.kind !== "file") {
        return file;
      }
      switch (suffix(entry.name)) {
        case "zip": case "gz": case "tar":
          return archive;
        case "pdf": case "txt": case "md":
          return fileText;
        default: return isImageName(entry.name) ? image : file;
      }
    },
  },
  {
    id: "modified", title: t`Modified`, width: 123, isSortable: true,
    value: entry => {
      if (!entry.details) return "";
      if (entry.details === "busy") return t.string`…`;
      if (entry.details === "unknown") return t.string`Unknown`;
      const date = new Date(Number(entry.details.mtimeNs / 1_000_000n));
      if (!Number.isFinite(date.getTime())) return t.string`Unknown`;
      return date.getFullYear() === new Date().getFullYear() ? MODIFIED.format(date) : OTHER_YEAR.format(date);
    },
  },
  {
    id: "size", title: t`Size`, width: 79, isNumeric: true, isSortable: true,
    value: entry => {
      if (entry.kind !== "file") return t.string`—`;
      if (!entry.details) return "";
      if (entry.details === "busy") return t.string`…`;
      if (entry.details === "unknown" || entry.details.size === undefined) return t.string`Unknown`;
      const size = Number(entry.details.size);
      const unit = Math.min(SIZES.length - 1, Math.floor(Math.log10(Math.max(1, size)) / 3));
      return SIZES[unit].format(size / 1000 ** unit);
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
  const { path, contentKey, title, snapshot, rows, details, byName, selected, sort, emptyText, testID, onSelect, onSort, onOpen } = props;
  const cache = useContext(FolderCacheContext);
  const pixels = Math.ceil(16 * useDisplayScale());
  const { picture, onRowsInView } = useVisiblePictures(cache, {
    snapshot, size: { width: pixels, height: pixels },
  }, path, byName);
  const visible = useVisibleDetails(cache, path, details ? undefined : snapshot, byName);
  const values = details ?? visible.details;
  // Table caches cell text by row identity. Keep the original row for
  // thumbnail ownership and distinguish a missed lookup from one in flight.
  const measured = useMemo(() => {
    const result = new Map<string, ListEntry>();
    for (const [name, value] of values) {
      const row = byName.get(name);
      if (row) result.set(name, { ...row, details: value ?? "unknown" });
    }
    return result;
  }, [values, byName]);
  // Reversing a complete reading keeps the rows and their formatted cells.
  const displayed = useMemo(() => measured.size ? rows.map(row => measured.get(row.name) ?? row) : rows, [rows, measured]);
  const columns = useMemo(() => [
    { ...COLUMNS[0], picture: (row: ListEntry) => picture(byName.get(row.name) ?? row) },
    COLUMNS[1], COLUMNS[2], COLUMNS[3],
  ], [picture, byName]);
  const canOpen = (keys: readonly string[]) =>
    keys.length === 1 && rows.some(row => row.name === keys[0] && isOpenable(row));
  useCommandHandler(Open, () => onOpen(selected[0]), { isEnabled: canOpen(selected) });
  useCommandHandler(SelectAll, () => onSelect(rows.map(rowKey)), { isEnabled: rows.length > 0 });

  return (
    <Table
      label={title}
      rows={displayed}
      rowKey={rowKey}
      columns={columns}
      isOpenable={isOpenable}
      selected={selected}
      sort={sort}
      emptyText={emptyText}
      shouldBounce
      shouldAutoFocus
      reveal={selected.length === 1 ? selected[0] : undefined}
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
          onOpen(keys[0]);
        }
      }}
    />
  );
};
