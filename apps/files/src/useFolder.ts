import { createContext, useCallback, useContext, useLayoutEffect, useRef, useSyncExternalStore } from "react";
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
  // A held refresh may leave an existing reader on its last complete rows.
  // Subscribe alone is too early: a new visit must first commit fresh rows.
  const displayed = useRef<string | undefined>(undefined);
  const snapshot = useSyncExternalStore(subscribe, () => cache.get(path, displayed.current === path));
  useLayoutEffect(() => {
    displayed.current = snapshot === undefined ? undefined : path;
  }, [path, snapshot]);
  return { snapshot, preload: target => { void cache.preload(target); } };
});
