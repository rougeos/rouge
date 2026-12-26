import { createContext, useContext, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import type { FilesWindows, WindowState } from "./windowState.ts";

export interface WindowStateController {
  readonly state: WindowState;
  readonly get: () => WindowState | undefined;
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
  return { state, get: window.get, cancelRestore: window.cancelRestore, update: window.update };
});
