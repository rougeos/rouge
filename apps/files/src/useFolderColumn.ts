import { useContext, useLayoutEffect, useMemo, useRef } from "react";
import { controller } from "@rouge-kit/react";
import { folderRows } from "./folderRows.ts";
import { FolderCacheContext, useFolder } from "./useFolder.ts";
import type { NavigationController } from "./useNavigation.ts";
import type { WindowState } from "./windowState.ts";

// Only neighboring columns subscribe here. The current column, icons and
// list use the browser or chooser's existing rows, including its search.
export const useFolderColumn = controller(function useFolderColumn(
  path: string, direction: WindowState["direction"], go: NavigationController["go"],
) {
  const cache = useContext(FolderCacheContext);
  const { snapshot, byteTitle } = useFolder(path);
  const { rows, byName } = useMemo(() => folderRows(snapshot, direction, ""), [snapshot, direction]);

  // A queued gesture can outlive this pane, its directory or the visit
  // it was shown beside. Navigation checks the visit before updating it.
  const active = useRef<typeof select | undefined>(undefined);
  function select(keys: readonly string[]) {
    if (active.current === select && snapshot && !snapshot.error && cache?.get(path) === snapshot
      && keys.every(key => byName.has(key))) {
      go(path, keys);
    }
  }
  useLayoutEffect(() => {
    active.current = select;
    return () => { active.current = undefined; };
  });

  return { snapshot, byteTitle, rows, select };
});
