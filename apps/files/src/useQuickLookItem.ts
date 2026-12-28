import { useId, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { QuickLookItem } from "@rouge-kit/components";
import { controller, type DecodedImage } from "@rouge-kit/react";
import type { FolderCache, FolderEntry } from "./folderCache.ts";
import { quickLookSource } from "./quickLookSource.ts";
import { useVisiblePictures, type Thumbnails } from "./useVisiblePictures.ts";
import type { WindowState } from "./windowState.ts";

export interface QuickLookItemController {
  readonly item: QuickLookItem | undefined;
  readonly picture: (entry: FolderEntry) => DecodedImage | undefined;
  readonly onRowsInView: (keys: readonly string[]) => void;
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
  const path = state?.path ?? "";
  const { picture, onRowsInView, published } = useVisiblePictures(cache, thumbnails, state?.path, byName);
  const source = useMemo(() => quickLookSource(cache, published), [cache, published]);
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
