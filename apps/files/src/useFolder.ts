import { createContext, useCallback, useContext, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";

export interface FolderController {
  readonly snapshot: FolderSnapshot | undefined;
  readonly preload: (path: string) => void;
}

export const FolderCacheContext = createContext<Pick<FolderCache, "get" | "subscribe" | "preload"> | undefined>(undefined);

export const useFolder = controller(function useFolder(path: string): FolderController {
  const cache = useContext(FolderCacheContext);
  if (cache === undefined) {
    throw new Error("Files requires a folder cache.");
  }
  const subscribe = useCallback((notify: () => void) => cache.subscribe(path, notify), [cache, path]);
  const snapshot = useSyncExternalStore(subscribe, () => cache.get(path));
  return { snapshot, preload: target => { void cache.preload(target); } };
});
