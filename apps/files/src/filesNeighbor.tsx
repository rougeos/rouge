import { useImperativeHandle, type FC, type Ref } from "react";
import type { TableSort } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { FilesColumn } from "./filesColumn.tsx";
import type { FolderSnapshot } from "./folderCache.ts";
import { useFolderColumn } from "./useFolderColumn.ts";
import type { NavigationController } from "./useNavigation.ts";

//
// Props.
//

export interface FilesNeighborProps {
  readonly path: string;
  readonly parent?: { readonly path: string; readonly snapshot: FolderSnapshot | undefined };
  readonly child?: string;
  readonly sort: TableSort;
  readonly testID: string;
  readonly ref: Ref<() => void>;
  readonly hasFileOpening: boolean;
  readonly onVisit: NavigationController["go"];
  readonly onPress: (keys: readonly string[]) => void;
  readonly onOpen: (keys: readonly string[]) => void;
}

//
// Style.
//

// The active and neighboring panes share FilesColumn.

//
// Component.
//

export const FilesNeighbor: FC<FilesNeighborProps> = props => {
  const { path, parent, child, sort, testID, ref, hasFileOpening, onVisit, onPress, onOpen } = props;
  const { snapshot, byteTitle, rows, byName, select } = useFolderColumn(path, sort.direction, onVisit, parent);
  const title = byteTitle || path.split("/").at(-1) || t`Files`;
  const selected = child && byName.get(child)?.kind === "directory" ? [child] : [];
  const emptyText = !snapshot ? t`Opening folder…` : snapshot.error ? t`Can’t open this folder` : t`This folder is empty`;

  // An arrow into a parent must validate the same listing as a row press.
  useImperativeHandle(ref, () => () => select(selected));

  return (
    <FilesColumn
      contentKey={`${sort.direction}/${path}`}
      title={title}
      rows={rows}
      selected={selected}
      emptyText={emptyText}
      testID={testID}
      isOpenable={key => {
        const kind = byName.get(key)?.kind;
        return kind === "directory" || kind === "file" && hasFileOpening;
      }}
      onOpen={onOpen}
      onSelect={keys => {
        onPress(keys);
        select(keys);
      }}
    />
  );
};
