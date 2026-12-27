import type { UUID } from "node:crypto";
import type { FileFacts } from "@rouge-kit/fs";
import { readPicture, readPixels, type PictureRequest } from "@rouge-kit/pictures";
import { decodedImage, type DecodedImage, type DecodedPixels } from "@rouge-kit/react";
import { THUMBNAIL_KINDS } from "./fileKinds.ts";
import type { FolderCache } from "./folderCache.ts";
import { ThumbnailQueue } from "./thumbnailQueue.ts";

interface ThumbnailKey {
  readonly opening: "home" | UUID;
  readonly path: string;
  readonly name: string;
  readonly size: PictureRequest["size"];
  readonly facts: FileFacts;
}

// Only contained thumbnails of THUMBNAIL_KINDS. The store must verify the
// bytes and the whole key, including the exact names and opened file facts.
export interface ThumbnailStore {
  readonly get: (key: ThumbnailKey, signal: AbortSignal) => Promise<DecodedPixels | undefined>;
  readonly put: (key: ThumbnailKey, pixels: DecodedPixels) => Promise<void>;
}

// A lookup only has the key. On cancellation release the original, but
// count the lookup until it settles. At most two may outlive their rows.
const reading = new WeakMap<ThumbnailStore, Set<AbortSignal>>();

function lookup(store: ThumbnailStore, key: ThumbnailKey, signal: AbortSignal) {
  const pending = reading.get(store) ?? new Set<AbortSignal>();
  if (signal.aborted || pending.size >= 2) {
    return;
  }
  reading.set(store, pending);
  pending.add(signal);
  return new Promise<DecodedPixels | undefined>((resolve, reject) => {
    const cancel = () => resolve(undefined);
    signal.addEventListener("abort", cancel, { once: true });
    const read = async () => {
      try {
        return await store.get(key, signal);
      } finally {
        signal.removeEventListener("abort", cancel);
        pending.delete(signal);
      }
    };
    void read().then(resolve, reject);
  });
}

// One pending save per store, across all windows and queues. Let later
// thumbnails display without queuing their pixels behind a slow write.
const writing = new WeakSet<ThumbnailStore>();

async function saveIfIdle(store: ThumbnailStore, key: ThumbnailKey, pixels: DecodedPixels) {
  if (writing.has(store)) {
    return;
  }
  writing.add(store);
  try {
    await store.put(key, pixels);
  } finally {
    writing.delete(store);
  }
}

export function visiblePictures(
  cache: Pick<FolderCache, "readThumbnail">, size: PictureRequest["size"], notify: () => void,
  read?: typeof readPicture | ThumbnailStore, decode = readPixels,
) {
  return new ThumbnailQueue<DecodedImage>(async (path, entry, signal) => {
    // Published images may still be in use by Quick Look.
    let held: DecodedImage | undefined;
    let save: (() => Promise<void>) | undefined;
    try {
      const result = await cache.readThumbnail(path, entry, signal, async (file, facts, opening, shared) => {
        const request: PictureRequest = {
          file, size, fit: "contain", formats: THUMBNAIL_KINDS, isBackground: true, signal,
        };
        const reader = read ?? shared ?? readPicture;
        if (typeof reader === "function") {
          const response = await reader(request);
          if (response.kind === "picture") {
            held = response.image;
          }
          return held;
        }

        const store = reader;
        const key = { opening, path, name: entry.name, size, facts };
        try {
          const pixels = await lookup(store, key, signal);
          if (pixels && !signal.aborted && pixels.width <= size.width && pixels.height <= size.height) {
            const made = decodedImage(pixels);
            // A full image budget leaves the icon. Decoding again cannot help.
            if (made.kind === "tooLarge") {
              return;
            }
            if (made.kind === "decoded") {
              held = made.image;
              return held;
            }
          }
        } catch {
          // An unreadable entry is a miss. The original is still open.
        }

        signal.throwIfAborted();
        const response = await decode(request);
        if (response.kind === "pixels" && !signal.aborted) {
          const made = decodedImage(response.pixels);
          if (made.kind === "decoded") {
            held = made.image;
            save = () => saveIfIdle(store, key, response.pixels);
          }
        }
        return held;
      });
      if (result === held) {
        // Only after rechecking and closing the original. The native image
        // has copied its bytes. A failed write must not delay or hide it.
        if (save && !signal.aborted) {
          void save().catch(() => {});
        }
        held = undefined;
      }
      return result;
    } finally {
      // A rejected source check or failed close leaves the image with us.
      held?.release();
    }
  }, notify, undefined, picture => picture.release());
}
