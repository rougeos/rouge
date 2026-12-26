import { useCallback, useId, useLayoutEffect, useMemo, useReducer, useRef, useState } from "react";
import type { QuickLookItem } from "@rouge-kit/components";
import type { PictureRequest, readPicture } from "@rouge-kit/pictures";
import { controller, type DecodedImage } from "@rouge-kit/react";
import type { FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { quickLookSource } from "./quickLookSource.ts";
import { visiblePictures, type ThumbnailStore } from "./visiblePictures.ts";
import type { WindowState } from "./windowState.ts";

interface Thumbnails {
  readonly snapshot: FolderSnapshot | undefined;
  readonly size: PictureRequest["size"];
  readonly read?: typeof readPicture | ThumbnailStore;
}

export interface QuickLookItemController {
  readonly item: QuickLookItem | undefined;
  readonly picture: (entry: FolderEntry) => DecodedImage | undefined;
  readonly onRowsInView: (keys: readonly string[]) => void;
}

interface VisibleRows {
  keys: readonly string[];
  update?: () => void;
}

interface Showing {
  readonly revision: number;
  readonly target?: { readonly name: string; readonly kind: string };
  readonly item?: QuickLookItem;
}

export const useQuickLookItem = controller(function useQuickLookItem(
  cache: Pick<FolderCache, "openForQuickLook" | "readThumbnail">,
  thumbnails: Thumbnails,
  state: WindowState | undefined,
  byName: ReadonlyMap<string, FolderEntry>,
  kind: string,
  isShowing: boolean,
): QuickLookItemController {
  const { snapshot, size: { width, height }, read } = thumbnails;
  const path = state?.path ?? "";
  const isOpen = state !== undefined;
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
    if (!isOpen) {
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
    rows.update = () => queue.current?.pictures.update(path, byName, rows.keys, snapshot);
    rows.update();
    return () => { rows.update = undefined; };
  }, [rows, settings, path, byName, snapshot]);

  // A new size may never yield a picture. Clear the old one on render,
  // before the layout effect switches queues.
  const picture = useCallback((row: FolderEntry) => {
    const current = queue.current;
    return isOpen && current?.settings === settings ? current.pictures.picture(path, row) : undefined;
  }, [isOpen, settings, path, version]);
  const source = useMemo(() => quickLookSource(cache, {
    picture: (folder, row) => queue.current?.pictures.picture(folder, row),
  }), [cache]);
  const entry = isShowing && state?.selected.length === 1 ? byName.get(state.selected[0]) : undefined;
  const target = useMemo(() => entry?.kind === "file" ? { name: entry.label ?? entry.name, kind } : undefined,
    [source, path, entry, kind]);

  // Give the shell the new name and key in the same render. Only the
  // committed target can borrow the source to open the file.
  const prefix = useId();
  const [shown, setShown] = useState<Showing>({ revision: 0 });
  const active = useRef<Showing | undefined>(undefined);
  const revision = shown.target === target ? shown.revision : shown.revision + 1;
  const thumbnail = shown.target === target ? shown.item?.thumbnail : undefined;
  const item = useMemo<QuickLookItem | undefined>(() => target && ({
    id: `${prefix}:${revision}`,
    name: target.name,
    kind: target.kind,
    thumbnail,
    async open(signal) {
      const current = active.current;
      if (!current?.item || current.target !== target) {
        throw new DOMException("Aborted", "AbortError");
      }
      return current.item.open(signal);
    },
  }), [target, prefix, revision, thumbnail]);

  useLayoutEffect(() => () => {
    active.current = undefined;
    source.close();
  }, [source]);
  // A thumbnail can arrive on its own. Keep the same showing for it.
  useLayoutEffect(() => {
    const selected = source.select(path, entry, kind);
    if (selected !== shown.item || target !== shown.target) {
      const next = { target, revision, item: selected };
      active.current = next;
      setShown(next);
    }
  });

  return { item, picture, onRowsInView };
});
