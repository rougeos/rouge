import { useCallback, useLayoutEffect, useRef } from "react";
import { linkedFolders } from "@rouge-kit/fs";
import type { PictureRequest, readPicture } from "@rouge-kit/pictures";
import { controller } from "@rouge-kit/react";
import type { DialogState } from "./dialogRequest.ts";
import { previewMime } from "./fileKinds.ts";
import type { FileChooser } from "./fileRequests.ts";
import type { FolderCache, FolderEntry } from "./folderCache.ts";
import { folderRows } from "./folderRows.ts";
import { useDialogLinks, type DialogLinksController } from "./useDialogLinks.ts";
import { useNavigation, type NavigationController } from "./useNavigation.ts";
import { useQuickLookItem, type QuickLookItemController } from "./useQuickLookItem.ts";

export interface DialogRowsController extends QuickLookItemController {
  readonly rows: readonly FolderEntry[];
  readonly createFolder: (name: string) => Promise<"inactive" | "created" | "selected">;
  readonly navigation: NavigationController;
  readonly links: Omit<DialogLinksController, "listing" | "show">;
}

// True follows a single selection. Attach can instead inspect one selected
// name. The window clears that target on dismissal or when the item is lost.
export type DialogQuickLook = boolean | {
  readonly request: FileChooser["dialog"];
  readonly snapshot: NonNullable<DialogState["snapshot"]>;
  readonly name: string;
};

// Mount once per live request.
export const useDialogRows = controller(function useDialogRows(
  request: FileChooser["dialog"], state: DialogState, cache: FolderCache,
  size: PictureRequest["size"], quickLook: DialogQuickLook, read?: typeof readPicture,
): DialogRowsController {
  const following = useRef<object | undefined>(undefined);
  const current = useRef<typeof createFolder | undefined>(undefined);
  function stopFollowing() {
    following.current = undefined;
  }
  useLayoutEffect(() => {
    current.current = createFolder;
    return () => { current.current = undefined; };
  });
  // Search also retires a follow-up when there is no selection to clear.
  const navigation = useNavigation({
    state, get: request.get, update: change => request.update(state, change), cancelRestore: stopFollowing,
  });
  useLayoutEffect(() => stopFollowing, [request, navigation.search]);
  const links = useDialogLinks(request, state, navigation, cache, linkedFolders);
  const { listing, show } = links;
  // Only the picture reader sees one name. Requests can share a snapshot
  // and a refresh can keep the exact row. A lost target must not fall back
  // to a different file left selected by a filter.
  const preview = typeof quickLook === "boolean" ? state : {
    ...state,
    selected: request.allowsSeveral && quickLook.request === request && request.get() === state
      && quickLook.snapshot === state.snapshot && !state.isMatching && state.selected.includes(quickLook.name)
      ? [quickLook.name] : [],
  };
  const kind = previewMime(preview.selected[0] ?? "") ?? "application/octet-stream";
  // Resolve against the visible rows. Only the full listing advances
  // the thumbnail revision, even when a filter rebuilds those rows.
  const { item, picture, onRowsInView } = useQuickLookItem(
    cache, { size, snapshot: state.snapshot, read }, preview, listing.byName, kind, quickLook !== false,
  );
  const report = useCallback((keys: readonly string[]) => {
    show(keys);
    onRowsInView(keys);
  }, [show, onRowsInView]);

  // Visits and edits replace the selection object, even if the keys
  // happen to match. The parent listing refresh keeps it intact.
  async function createFolder(name: string): ReturnType<DialogRowsController["createFolder"]> {
    if (current.current !== createFolder || following.current) return "inactive";
    const operation = following.current = {};
    try {
      const created = await request.createFolder(state, name);
      if (!created) return "inactive";
      const next = request.get();
      if (following.current !== operation || !next || next.selected !== state.selected
        || !created.confirmed || next.snapshot !== created.confirmed || cache.get(next.path) !== next.snapshot) return "created";
      const row = folderRows(next.visible, next.direction, navigation.search).byName.get(name);
      if (row?.kind !== "directory") return "created";
      request.update(next, { selected: [name] });
      return "selected";
    } finally {
      if (following.current === operation) stopFollowing();
    }
  }

  return { rows: listing.rows, createFolder, navigation, links, item, picture, onRowsInView: report };
});
