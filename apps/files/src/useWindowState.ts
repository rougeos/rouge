import { createContext, useContext, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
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
  const state = useSyncExternalStore(window.subscribe, window.get);
  return {
    state, get: window.get, retainSelection: window.retainSelection,
    cancelRestore: window.cancelRestore, update: window.update,
  };
});
