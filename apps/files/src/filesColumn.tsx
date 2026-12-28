import { useMemo, type FC, type ReactNode } from "react";
import { List } from "@rouge-kit/components";
import { useLocale, type Text } from "@rouge-kit/intl";
import { fileIcon } from "./fileIcon.ts";
import type { FolderEntry } from "./folderCache.ts";

//
// Props.
//

export interface FilesColumnProps {
  readonly contentKey: string;
  readonly title: Text;
  readonly rows: readonly FolderEntry[];
  readonly selected: readonly string[];
  readonly shouldAutoFocus?: boolean;
  readonly emptyText?: Text;
  readonly emptyContent?: ReactNode;
  readonly testID: string;
  readonly onSelect?: (keys: string[]) => void;
}

//
// Style.
//

// All panes use Kit’s standard List rows and selection.

//
// Component.
//

export const FilesColumn: FC<FilesColumnProps> = props => {
  const { contentKey, title, rows, selected, shouldAutoFocus, emptyText, emptyContent, testID, onSelect } = props;
  const { direction } = useLocale();
  const arrow = direction === "rtl" ? "‹" : "›";
  const items = useMemo(() => rows.map(row => ({
    id: row.name,
    title: row.label ?? row.name,
    icon: fileIcon(row),
    accessory: row.kind === "directory" ? arrow : undefined,
  } as const)), [rows, arrow]);

  return (
    <List
      label={title}
      items={items}
      selectionMode="multiple"
      selected={selected}
      titleCut="middle"
      reveal={selected.length === 1 ? selected[0] : undefined}
      contentKey={contentKey}
      emptyText={emptyText}
      emptyContent={emptyContent}
      shouldBounce
      shouldAutoFocus={shouldAutoFocus}
      testID={testID}
      onSelectionChange={onSelect}
    />
  );
};
