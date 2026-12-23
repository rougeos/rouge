import { useCallback } from "react";
import { linkedFolders } from "@rouge-kit/fs";
import type { PictureRequest, readPicture } from "@rouge-kit/pictures";
import { controller } from "@rouge-kit/react";
import type { DialogState } from "./dialogRequest.ts";
import { previewMime } from "./fileKinds.ts";
import type { FileChooser } from "./fileRequests.ts";
import type { FolderCache, FolderEntry } from "./folderCache.ts";
import { useDialogLinks, type DialogLinksController } from "./useDialogLinks.ts";
import { useNavigation, type NavigationController } from "./useNavigation.ts";
import { useQuickLookItem, type QuickLookItemController } from "./useQuickLookItem.ts";

export interface DialogRowsController extends QuickLookItemController {
  readonly rows: readonly FolderEntry[];
  readonly navigation: NavigationController;
  readonly links: Omit<DialogLinksController, "listing" | "show">;
}

// Mount once per live request. Its window decides when to show Quick Look.
export const useDialogRows = controller(function useDialogRows(
  request: FileChooser["dialog"], state: DialogState, cache: FolderCache,
  size: PictureRequest["size"], isShowing: boolean, read?: typeof readPicture,
): DialogRowsController {
  const navigation = useNavigation({ state, get: request.get, update: change => request.update(state, change) });
  const links = useDialogLinks(request, state, navigation, cache, linkedFolders);
  const { listing, show } = links;
  // A pending filter can hide a still-selected file. Only the full listing
  // advances the thumbnail revision, even when a filter rebuilds the rows.
  const kind = previewMime(state.selected[0] ?? "") ?? "application/octet-stream";
  const { item, picture, onRowsInView } = useQuickLookItem(
    cache, { size, snapshot: state.snapshot, read }, state, listing.byName, kind, isShowing,
  );
  const report = useCallback((keys: readonly string[]) => {
    show(keys);
    onRowsInView(keys);
  }, [show, onRowsInView]);

  return { rows: listing.rows, navigation, links, item, picture, onRowsInView: report };
});
