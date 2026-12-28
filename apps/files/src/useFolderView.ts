import { useContext, useState, useSyncExternalStore } from "react";
import { controller, log } from "@rouge-kit/react";
import { FilesWindowContext } from "./useWindowState.ts";
import type { FilesView } from "./windowState.ts";

export interface FolderViewController {
  readonly view: FilesView;
  readonly changeView: (view: FilesView) => void;
}

// The presentation belongs to the window. Changing it must not start a
// new visit or invalidate a selection that is still being restored.
export const useFolderView = controller(function useFolderView(): FolderViewController {
  const window = useContext(FilesWindowContext);
  if (!window) {
    throw new Error("Files requires a window");
  }
  const { subscribe, get, set } = window.view;
  const saved = useSyncExternalStore(subscribe, get);
  const [unsaved, setUnsaved] = useState<FilesView>();
  return {
    view: unsaved ?? saved,
    changeView(next) {
      try {
        set(next);
        setUnsaved(undefined);
      } catch {
        if (!unsaved) {
          log("[Files] Unable to save the folder view");
        }
        setUnsaved(next);
      }
    },
  };
});
