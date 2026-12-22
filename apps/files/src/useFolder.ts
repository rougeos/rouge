import { createContext, useCallback, useContext, useEffect, useLayoutEffect, useRef, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import { byteLabel, nameBytes } from "./byteNames.ts";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";

export interface FolderController {
  readonly byteTitle?: string;
  readonly snapshot: FolderSnapshot | undefined;
  readonly preload: (path: string) => void;
}

export const FolderCacheContext = createContext<Pick<FolderCache, "get" | "subscribe" | "preload"> | undefined>(undefined);

export const useFolder = controller(function useFolder(path: string, favorites?: readonly string[]): FolderController {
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
  // Hint only the first set of visible favorites after Home commits. A later
  // filesystem change must not restart a scan of folders the cache evicted.
  const hinted = useRef(false);
  useEffect(() => {
    if (hinted.current || path !== "" || !favorites || !snapshot || snapshot.error) {
      return;
    }
    hinted.current = true;
    // Keep two reader slots free for navigation and refresh. Closing the
    // cache also resolves pending reads, so check Home again before each hint.
    let active = true;
    const warm = async () => {
      for (const name of favorites) {
        if (!active || cache.get("") !== snapshot) {
          return;
        }
        if (snapshot.entries.some(entry => entry.kind === "directory" && entry.name === name)) {
          await cache.preload(name);
        }
      }
    };
    void warm();
    return () => { active = false; };
  }, [cache, path, favorites, snapshot]);

  // A restored byte name may have no cached parent. Opening it should
  // never wait for an extra listing solely to disambiguate the title.
  let byteTitle: string | undefined;
  const separator = path.lastIndexOf("/");
  if (path[separator + 1] === "\0") {
    const key = path.slice(separator + 1);
    const parent = cache.get(separator < 0 ? "" : path.slice(0, separator));
    byteTitle = parent?.entries.find(row => row.name === key)?.label ?? byteLabel(nameBytes(key));
  }
  return { snapshot, byteTitle, preload: target => { void cache.preload(target); } };
});
