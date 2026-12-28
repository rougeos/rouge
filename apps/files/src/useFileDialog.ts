import { createContext, useContext } from "react";
import { controller, mayConfirm, useDisplayScale } from "@rouge-kit/react";
import type { DialogState } from "./dialogRequest.ts";
import type { FileChooser } from "./fileRequests.ts";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";
import { useDialogRows, type DialogRowsController } from "./useDialogRows.ts";

interface Source {
  readonly chooser: FileChooser;
  readonly state: DialogState;
  readonly cache: FolderCache;
}

export const FileDialogContext = createContext<Source | undefined>(undefined);

// Single selections follow the table. A group keeps its selection and
// compares one member at a time, only in the listing it came from.
export interface FilePreview {
  readonly snapshot: FolderSnapshot;
  readonly name?: string;
}

export interface FileDialogController extends Pick<FileChooser, "hasDestinationHint" | "allowsSeveral" | "acceptLabel" | "check">,
  Pick<DialogRowsController, "navigation" | "links" | "rows" | "item" | "picture" | "onRowsInView"> {
  readonly state: DialogState;
  readonly mayConfirm: () => boolean;
  readonly changeName: (name: string) => void;
  readonly changeFilter: (filter: number | undefined) => void;
  readonly changeOrder: (direction: DialogState["direction"]) => void;
  readonly cancel: () => void;
}

// Read the scale inside the request's own Window. Only this exact render
// can edit or confirm the name, selection and destination that it shows.
export const useFileDialog = controller(function useFileDialog(preview?: FilePreview): FileDialogController {
  const source = useContext(FileDialogContext);
  if (!source) {
    throw new Error("File dialog requires a request");
  }
  const { chooser, state, cache } = source;
  const { dialog, hasDestinationHint, allowsSeveral, acceptLabel, check } = chooser;
  const pixels = Math.ceil(16 * useDisplayScale());
  const isShowing = !!preview && preview.snapshot === state.snapshot && !state.isMatching;
  const { navigation, links, rows, item, picture, onRowsInView } = useDialogRows(
    dialog, state, cache, { width: pixels, height: pixels },
    isShowing && preview.name !== undefined ? { request: dialog, snapshot: preview.snapshot, name: preview.name } : isShowing,
  );
  return {
    state, hasDestinationHint, allowsSeveral, acceptLabel, check, navigation, links, rows, item, picture, onRowsInView, mayConfirm,
    changeName: name => { dialog.update(state, { name }); },
    changeFilter: filter => dialog.setFilter(state, filter),
    changeOrder: direction => { dialog.update(state, { direction }); },
    cancel: dialog.cancel,
  };
});
