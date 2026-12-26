import { createContext, useContext, useLayoutEffect, useSyncExternalStore } from "react";
import { addWindowSignalListener, controller, log, SurfaceContext } from "@rouge-kit/react";
import type { FilesWindows, WindowState } from "./windowState.ts";

export interface WindowStateController {
  readonly state: WindowState;
  readonly get: () => WindowState | undefined;
  readonly retainSelection?: (state: WindowState, names: ReadonlySet<string>) => void;
  readonly cancelRestore?: () => void;
  readonly update: (change: Partial<WindowState>) => void;
}

export const FilesWindowContext = createContext<ReturnType<FilesWindows["open"]> | undefined>(undefined);

export const useWindowState = controller(function useWindowState(): WindowStateController {
  const window = useContext(FilesWindowContext);
  if (!window) {
    throw new Error("Files requires a window");
  }
  const surface = useContext(SurfaceContext);
  useLayoutEffect(() => {
    if (!surface) return;
    return addWindowSignalListener(({ kind }) => {
      if (kind !== "focus") return;
      try {
        window.activate();
      } catch {
        log("[Files] Unable to remember the active browser");
      }
    }, surface);
  }, [window, surface]);
  const state = useSyncExternalStore(window.subscribe, window.get);
  return {
    state, get: window.get, retainSelection: window.retainSelection,
    cancelRestore: window.cancelRestore, update: window.update,
  };
});
