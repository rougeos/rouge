import { useCallback, useLayoutEffect, useMemo, useReducer, useRef } from "react";
import type { PictureRequest, readPicture } from "@rouge-kit/pictures";
import { controller } from "@rouge-kit/react";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import type { FolderPictures } from "./useFolder.ts";
import { visiblePictures, type ThumbnailStore } from "./visiblePictures.ts";

export interface Thumbnails {
  readonly snapshot: FolderSnapshot | undefined;
  readonly size: PictureRequest["size"];
  readonly read?: typeof readPicture | ThumbnailStore;
}

interface VisibleRows {
  keys: readonly string[];
  update?: () => void;
}

export const useVisiblePictures = controller(function useVisiblePictures(
  source: FolderPictures | undefined,
  thumbnails: Thumbnails,
  path: string | undefined,
  byName: ReadonlyMap<string, FolderEntry>,
) {
  const { snapshot, size: { width, height }, read } = thumbnails;
  const cache = source && "readThumbnail" in source ? source : undefined;
  const isOpen = path !== undefined && cache !== undefined;
  // A table can report during its first layout, before our own effect.
  // Give each open request its own rows, including any late callbacks.
  const rows = useMemo<VisibleRows>(() => ({ keys: [] }), [isOpen]);
  const settings = useMemo(() => ({ cache, size: { width, height }, read }), [cache, width, height, read]);
  const [version, refresh] = useReducer((value: number) => value + 1, 0);
  const queue = useRef<{
    settings: typeof settings;
    pictures: ReturnType<typeof visiblePictures>;
  } | undefined>(undefined);

  // Only committed views can borrow background slots. Dismissing the
  // panel leaves its table alive. Finishing a dialog retires both.
  useLayoutEffect(() => {
    if (!isOpen || !settings.cache) {
      return;
    }
    const pictures = visiblePictures(settings.cache, settings.size, refresh, settings.read);
    queue.current = { settings, pictures };
    return () => {
      queue.current = undefined;
      pictures.close();
    };
  }, [isOpen, settings]);

  // A scroll retires work immediately, even if a result is about to
  // arrive. Reapply the keys when a replacement keeps the same name.
  const onRowsInView = useCallback((visible: readonly string[]) => {
    rows.keys = visible;
    rows.update?.();
  }, [rows]);
  useLayoutEffect(() => {
    if (path === undefined) return;
    rows.update = () => queue.current?.pictures.update(path, byName, rows.keys, snapshot);
    rows.update();
    return () => { rows.update = undefined; };
  }, [rows, settings, path, byName, snapshot]);

  // A new size may never yield a picture. Clear the old one on render,
  // before the layout effect switches queues.
  const picture = useCallback((row: FolderEntry) => {
    const current = queue.current;
    return path !== undefined && current?.settings === settings ? current.pictures.picture(path, row) : undefined;
  }, [settings, path, version]);

  // A late thumbnail can join a selection without changing the source
  // of the foreground file or reopening it.
  const published = useMemo(() => ({
    picture: (folder: string, row: FolderEntry) => queue.current?.pictures.picture(folder, row),
  }), []);
  return { picture, onRowsInView, published };
});
