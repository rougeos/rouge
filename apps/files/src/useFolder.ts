import { createContext, useCallback, useContext, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import type { keepInDock } from "@rouge-kit/system/dock-folders";
import { byteLabel, nameBytes } from "./byteNames.ts";
import type { FolderCache, FolderSnapshot, VolumeFolders } from "./folderCache.ts";
import type { ClipboardWriter } from "./useFileClipboard.ts";
import type { TrashReader } from "./useTrash.ts";
import type { TrashWriter } from "./useTrashSelection.ts";

export interface FolderController {
  readonly byteTitle?: string;
  readonly snapshot: FolderSnapshot | undefined;
  readonly preload: (path: string) => void;
  readonly retry: () => void;
}

export type FolderPictures = Pick<FolderCache, "readThumbnail"> | Pick<VolumeFolders, "volumeOpening">;
type FolderSource = FolderPictures & Pick<FolderCache,
  "get" | "subscribe" | "preload" | "observeDetails" | "sortReading" | "subscribeSort"> & {
  /** The Files folder, where what is listed has a path that an app can be given. A disk that was put in has none. */
  readonly home?: string;
  readonly keepInDock?: typeof keepInDock;
  readonly edits?: Pick<FolderCache, "prepareCreateFolder" | "prepareRename">;
  readonly trash?: TrashWriter;
  readonly clipboard?: ClipboardWriter;
  readonly trashReader?: TrashReader;
};
export const FolderCacheContext = createContext<FolderSource | undefined>(undefined);

export const useFolder = controller(function useFolder(path: string, favorites?: readonly string[]): FolderController {
  const cache = useContext(FolderCacheContext);
  if (cache === undefined) {
    throw new Error("Files requires a folder cache.");
  }
  const subscribe = useCallback((notify: () => void) => cache.subscribe(path, notify), [cache, path]);
  // A held refresh may leave an existing reader on its last complete rows.
  // Subscribe alone is too early: a new visit must first commit fresh rows.
  const visit = useMemo(() => ({ cache, path }), [cache, path]);
  const displayed = useRef<typeof visit | undefined>(undefined);
  const snapshot = useSyncExternalStore(subscribe, () => cache.get(path, displayed.current === visit));
  useLayoutEffect(() => {
    displayed.current = snapshot === undefined ? undefined : visit;
    return () => { displayed.current = undefined; };
  }, [visit, snapshot]);

  // A retry joins a read already in flight. The cache keeps an identical
  // failure without notifying us, so end progress when that read settles.
  const [retrying, setRetrying] = useState<{ visit: typeof visit; snapshot: FolderSnapshot }>();
  const retry = async () => {
    if (!snapshot?.error || displayed.current !== visit || cache.get(path, true) !== snapshot) {
      return;
    }
    const request = { visit, snapshot };
    setRetrying(request);
    try {
      await cache.preload(path);
    } catch {
      // A declined read leaves the last known failure in place.
    } finally {
      setRetrying(current => current === request ? undefined : current);
    }
  };

  // A new account mapping gets one round of hints. Redrawing or refreshing
  // the Files folder alone must not restart a scan of folders the cache evicted.
  // A round that a change in the Files folder stops partway is taken up by the next
  // listing. A place counts once it has been asked for, not when the round starts.
  const hinted = useRef<{ readonly favorites: readonly string[]; readonly asked: Set<string>; isDone: boolean }>(undefined);
  useEffect(() => {
    if ("volumeOpening" in cache || path !== "" || !favorites || !snapshot || snapshot.error) {
      return;
    }
    const previous = hinted.current;
    const isSameRound = previous?.favorites.length === favorites.length
      && previous.favorites.every((name, index) => name === favorites[index]);
    const round = isSameRound ? previous : { favorites, asked: new Set<string>(), isDone: false };
    hinted.current = round;
    if (round.isDone) {
      return;
    }
    // Keep two reader slots free for navigation and refresh. Closing the
    // cache also resolves pending reads, so check the Files folder again before each hint.
    let active = true;
    const warm = async () => {
      for (const name of favorites) {
        // The listing this window has stays current while it is only being read again.
        if (!active || cache.get("", true) !== snapshot) {
          return;
        }
        // Kit has resolved the destination. Only its first component is
        // listed in the Files folder. The cache opens the full path without following links.
        const root = name.split("/", 1)[0];
        if (!round.asked.has(name) && snapshot.entries.some(entry => entry.kind === "directory" && entry.name === root)) {
          round.asked.add(name);
          await cache.preload(name);
        }
      }
      round.isDone = true;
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
  return {
    snapshot: retrying?.visit === visit && retrying.snapshot === snapshot ? undefined : snapshot,
    byteTitle,
    preload: target => { void cache.preload(target); },
    retry,
  };
});
