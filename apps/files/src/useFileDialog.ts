import { createContext, useContext } from "react";
import { controller, mayConfirm, useDisplayScale } from "@rouge-kit/react";
import type { DialogState } from "./dialogRequest.ts";
import type { FileChooser } from "./fileRequests.ts";
import type { FolderCache } from "./folderCache.ts";
import { useDialogRows, type DialogRowsController } from "./useDialogRows.ts";

interface Source {
  readonly chooser: FileChooser;
  readonly state: DialogState;
  readonly cache: FolderCache;
}

export const FileDialogContext = createContext<Source | undefined>(undefined);

export interface FileDialogController extends Pick<FileChooser, "hasDestinationHint" | "allowsSeveral" | "acceptLabel" | "check">,
  Pick<DialogRowsController, "navigation" | "links" | "rows" | "picture" | "onRowsInView"> {
  readonly state: DialogState;
  readonly mayConfirm: () => boolean;
  readonly changeName: (name: string) => void;
  readonly changeFilter: (filter: number | undefined) => void;
  readonly changeOrder: (direction: DialogState["direction"]) => void;
  readonly cancel: () => void;
}

// Read the scale inside the request's own Window. Only this exact render
// can edit or confirm the name, selection and destination that it shows.
export const useFileDialog = controller(function useFileDialog(): FileDialogController {
  const source = useContext(FileDialogContext);
  if (!source) {
    throw new Error("File dialog requires a request");
  }
  const { chooser, state, cache } = source;
  const { dialog, hasDestinationHint, allowsSeveral, acceptLabel, check } = chooser;
  const pixels = Math.ceil(16 * useDisplayScale());
  const { navigation, links, rows, picture, onRowsInView } = useDialogRows(
    dialog, state, cache, { width: pixels, height: pixels }, false,
  );
  return {
    state, hasDestinationHint, allowsSeveral, acceptLabel, check, navigation, links, rows, picture, onRowsInView, mayConfirm,
    changeName: name => { dialog.update(state, { name }); },
    changeFilter: filter => dialog.setFilter(state, filter),
    changeOrder: direction => { dialog.update(state, { direction }); },
    cancel: dialog.cancel,
  };
});
