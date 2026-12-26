import { randomUUID } from "node:crypto";
import type { QuickLookItem } from "@rouge-kit/components";
import type { FolderCache, FolderEntry } from "./folderCache.ts";

// One source per browser or chooser. Feed it the single selected row from
// the committed view. Scrolling changes the thumbnail queue, not selection.
export function quickLookSource(
  cache: Pick<FolderCache, "openForQuickLook">,
  thumbnails: { picture(path: string, entry: FolderEntry): QuickLookItem["thumbnail"] },
) {
  let current: {
    path: string;
    entry: FolderEntry;
    item: QuickLookItem;
    lifetime: AbortController;
  } | undefined;

  function close() {
    const previous = current;
    current = undefined;
    previous?.lifetime.abort();
  }

  return {
    close,
    select(path: string, entry: FolderEntry | undefined, kind: string): QuickLookItem | undefined {
      if (!entry || entry.kind !== "file") {
        close();
        return undefined;
      }
      // A new listing can keep this exact row after an unrelated change.
      // A named edit or replacement gives the file a new row, even with
      // the same key. Never compare labels, which may contain byte escapes.
      if (current?.entry === entry && current.path === path && current.item.kind === kind) {
        if (!current.item.thumbnail) {
          const thumbnail = thumbnails.picture(path, entry);
          if (thumbnail) {
            current.item = { ...current.item, thumbnail };
          }
        }
        return current.item;
      }
      close();
      const lifetime = new AbortController();
      const item: QuickLookItem = {
        id: randomUUID(),
        name: entry.label ?? entry.name,
        kind,
        thumbnail: thumbnails.picture(path, entry),
        async open(signal) {
          const active = AbortSignal.any([lifetime.signal, signal]);
          active.throwIfAborted();
          const file = await cache.openForQuickLook(path, entry, active);
          // Selection can move between the reader handing over the file
          // and this continuation. After return Kit owns the handle.
          if (active.aborted) {
            await file.close();
            active.throwIfAborted();
          }
          return file;
        },
      };
      current = { path, entry, item, lifetime };
      return item;
    },
  };
}
