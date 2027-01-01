import { useContext, useLayoutEffect, useMemo, useRef } from "react";
import { useLocale } from "@rouge-kit/intl";
import { controller } from "@rouge-kit/react";
import type { FolderSnapshot } from "./folderCache.ts";
import { folderRows } from "./folderRows.ts";
import { FolderCacheContext, useFolder } from "./useFolder.ts";
import type { NavigationController } from "./useNavigation.ts";
import type { WindowState } from "./windowState.ts";

// Only neighboring columns subscribe here. The current column, icons and
// list use the browser or chooser's existing rows, including its search.
export const useFolderColumn = controller(function useFolderColumn(
  path: string, direction: WindowState["direction"], go: NavigationController["go"],
  parent?: { readonly path: string; readonly snapshot: FolderSnapshot | undefined },
) {
  const cache = useContext(FolderCacheContext);
  const { snapshot, byteTitle } = useFolder(path);
  // The names are in the order of the app's language, which can change.
  const { language } = useLocale();
  const { rows, byName } = useMemo(() => folderRows(snapshot?.error ? undefined : snapshot, direction, ""), [snapshot, direction, language]);

  // A queued gesture can outlive this pane, its directory or the visit
  // it was shown beside. Navigation checks the visit before updating it.
  const active = useRef<typeof select | undefined>(undefined);
  function select(keys: readonly string[]) {
    // Entering a preview depends on the folder that led to it. Going
    // back to an ancestor must still work when that folder disappears.
    if (parent && (!parent.snapshot || parent.snapshot.error || cache?.get(parent.path) !== parent.snapshot)) {
      return;
    }
    if (active.current === select && snapshot && !snapshot.error && cache?.get(path) === snapshot
      && keys.every(key => byName.has(key))) {
      go(path, keys);
    }
  }
  useLayoutEffect(() => {
    active.current = select;
    return () => { active.current = undefined; };
  });

  return { snapshot, byteTitle, rows, byName, select };
});
