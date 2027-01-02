import { useImperativeHandle, useMemo, useState, type FC, type ReactNode, type Ref } from "react";
import { List, type ItemEdit, type TableSort } from "@rouge-kit/components";
import { t, useLocale, type Text } from "@rouge-kit/intl";
import { placeName } from "./accountPlaces.ts";
import { fileIcon, type FolderSigns } from "./fileIcon.ts";
import { FilesMenu, type ClipboardActions, type TrashActions } from "./filesMenu.tsx";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { useFolderColumn } from "./useFolderColumn.ts";
import type { NavigationController } from "./useNavigation.ts";
import type { OpenFolder } from "./useOpenRow.ts";

//
// Props.
//

/** What the column of the window's own folder is given: the browser's rows, selection and actions. */
export interface CurrentColumn {
  readonly contentKey?: string;
  readonly title: Text;
  readonly rows: readonly FolderEntry[];
  readonly byName: ReadonlyMap<string, FolderEntry>;
  readonly selected: readonly string[];
  /** The row to bring into view when several are selected. */
  readonly reveal: string | undefined;
  readonly edit: ItemEdit | undefined;
  readonly emptyContent: ReactNode;
  readonly trash?: TrashActions;
  readonly clipboard?: ClipboardActions;
  readonly hasListFocus: boolean;
  readonly canOpen: (keys: readonly string[]) => boolean;
  readonly onOpen: (keys: readonly string[]) => void;
  readonly canOpenWith: (keys: readonly string[]) => boolean;
  readonly onOpenWith: (keys: readonly string[]) => void;
  readonly onRename: ((keys: readonly string[]) => void) | undefined;
  readonly onRenameSelection: (() => void) | undefined;
  readonly onSelect: ((keys: string[]) => void) | undefined;
}

export interface FilesColumnProps {
  readonly path: string;
  readonly parent?: { readonly path: string; readonly snapshot: FolderSnapshot | undefined };
  readonly child?: string;
  readonly current?: CurrentColumn;
  readonly sort: TableSort;
  readonly hasFileOpening: boolean;
  readonly signs?: FolderSigns;
  readonly testID: string;
  readonly ref: Ref<() => void>;
  readonly onVisit: NavigationController["go"];
  readonly onOpenIn: (keys: readonly string[], folder: OpenFolder) => void;
}

//
// Style.
//

// Every pane uses Kit’s standard List rows and selection.

//
// Component.
//

// Every column, whether its folder is the window's, an ancestor or the one shown. A press that moves
// the window keeps the same list, so that the second of a double press is counted on it.
export const FilesColumn: FC<FilesColumnProps> = props => {
  const { path, parent, child, current, sort, hasFileOpening, signs, testID, ref, onVisit, onOpenIn } = props;
  const { snapshot, byteTitle, rows, byName, select } = useFolderColumn(path, sort.direction, onVisit, parent);
  const title = current?.title ?? (byteTitle || placeName(path) || path.split("/").at(-1) || t`Files`);
  const selected = current?.selected ?? (child && byName.get(child)?.kind === "directory" ? [child] : []);
  const emptyText = current ? undefined
    : !snapshot ? t`Opening folder…` : snapshot.error ? t`Can’t open this folder` : t`This folder is empty`;
  const shown = current?.rows ?? rows;
  const { direction } = useLocale();
  const arrow = direction === "rtl" ? "‹" : "›";
  const items = useMemo(() => shown.map(row => ({
    id: row.name,
    title: row.label ?? row.name,
    icon: fileIcon(row, signs, path),
    accessory: row.kind === "directory" ? arrow : undefined,
  } as const)), [shown, arrow, signs, path]);

  // The browser asks for the selection to be shown again by changing its content key. Taking or
  // leaving the window's folder is no such request: the list stays where it was scrolled.
  const [asked, setAsked] = useState({ content: current?.contentKey, count: 0 });
  if (asked.content !== current?.contentKey) {
    const isAgain = asked.content !== undefined && current?.contentKey !== undefined;
    setAsked({ content: current?.contentKey, count: asked.count + (isAgain ? 1 : 0) });
  }

  // An arrow into a parent must validate the same listing as a row press.
  useImperativeHandle(ref, () => () => select(selected));

  return (
    <FilesMenu
      byName={current?.byName ?? byName}
      open={current && {
        selection: current.selected, canOpen: current.canOpen, onOpen: current.onOpen,
        canOpenWith: current.canOpenWith, onOpenWith: current.onOpenWith,
      }}
      trash={current?.trash}
      clipboard={current?.clipboard}
      hasListFocus={current?.hasListFocus}
      testID={`${testID}-context`}
      onRename={current?.onRename}
      onRenameSelection={current?.onRenameSelection}
    >
      <List
        label={title}
        items={items}
        selectionMode="multiple"
        selected={selected}
        titleCut="middle"
        reveal={current?.reveal ?? (selected.length === 1 ? selected[0] : undefined)}
        contentKey={`${sort.column}/${sort.direction}/${path}/${asked.count}`}
        emptyText={emptyText}
        emptyContent={current?.emptyContent}
        shouldBounce
        shouldAutoFocus={current ? true : undefined}
        edit={current?.edit}
        testID={testID}
        isOpenable={item => {
          if (current) {
            return current.canOpen([item.id]);
          }
          const kind = byName.get(item.id)?.kind;
          return kind === "directory" || kind === "file" && hasFileOpening;
        }}
        onOpen={keys => {
          if (current) {
            current.onOpen(keys);
            return;
          }
          // Open in another column visits it first, here in the same event.
          select(keys);
          onOpenIn(keys, { path, snapshot, byName });
        }}
        onSelectionChange={current ? current.onSelect : select}
      />
    </FilesMenu>
  );
};
