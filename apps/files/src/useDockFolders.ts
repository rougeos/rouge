// The dock owns both the order and the result of a change. Only a new
// reading changes the action offered in either menu (T2417).
import { useContext } from "react";
import { controller } from "@rouge-kit/react";
import { current, folders, useSystemValue } from "@rouge-kit/system";
import { dockFolders, isInDock } from "@rouge-kit/system/dock-folders";
import type { FolderSnapshot } from "./folderCache.ts";
import { originalPath } from "./homeTrash.ts";
import { FolderCacheContext } from "./useFolder.ts";

interface DockAction {
  readonly isKept: boolean;
  readonly apply: () => void;
}

export interface DockFoldersController {
  readonly action: (parent: string, name: string, listing: FolderSnapshot) => DockAction | undefined;
}

export const useDockFolders = controller(function useDockFolders(): DockFoldersController {
  const home = useContext(FolderCacheContext);
  const write = home?.keepInDock;
  const kept = useSystemValue(write && dockFolders);
  const standard = useSystemValue(write && folders.standard);
  return {
    action(parent, name, listing) {
      if (!write || kept.kind !== "value" || standard.kind !== "value" || home.get(parent) !== listing) {
        return;
      }
      // The same Files-relative bytes as a Put Back, including byte names
      // in the parent. Kit accepts up to 2,900 bytes and 32 places.
      const bytes = originalPath(parent, name);
      if (!bytes || bytes.length > 2900) {
        return;
      }
      const path = name.startsWith("\0") || parent.includes("\0") ? bytes : bytes.toString();
      const isKept = isInDock(kept.value, standard.value, path);
      if (!isKept && kept.value.length >= 32) {
        return;
      }
      return {
        isKept,
        apply() {
          // A source can have changed before the next render.
          if (current(dockFolders) === kept && current(folders.standard) === standard && home.get(parent) === listing) {
            void write(path, !isKept);
          }
        },
      };
    },
  };
});
