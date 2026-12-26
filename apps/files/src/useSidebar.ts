import { useContext, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import { FilesWindowContext } from "./useWindowState.ts";

export const useSidebar = controller(function useSidebar() {
  const window = useContext(FilesWindowContext);
  if (!window) {
    throw new Error("Files requires a window");
  }
  const { get, subscribe, resize, setCollapsed } = window.sidebar;
  const { width, isCollapsed } = useSyncExternalStore(subscribe, get);
  return { width, isCollapsed, resize, setCollapsed };
});
