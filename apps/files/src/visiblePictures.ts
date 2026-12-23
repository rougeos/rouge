import { readPicture, type PictureRequest } from "@rouge-kit/pictures";
import type { DecodedImage } from "@rouge-kit/react";
import { THUMBNAIL_KINDS } from "./fileKinds.ts";
import type { FolderCache } from "./folderCache.ts";
import { ThumbnailQueue } from "./thumbnailQueue.ts";

export function visiblePictures(
  cache: Pick<FolderCache, "readThumbnail">, size: PictureRequest["size"], notify: () => void, read = readPicture,
) {
  return new ThumbnailQueue<DecodedImage>(async (path, entry, signal) => {
    let held: DecodedImage | undefined;
    try {
      const result = await cache.readThumbnail(path, entry, signal, async file => {
        const response = await read({
          file, size, fit: "contain", formats: THUMBNAIL_KINDS, isBackground: true, signal,
        });
        // On noRoom keep the ordinary icon. A later visit can try again.
        // Published images may still be in use by Quick Look.
        if (response.kind === "picture") {
          held = response.image;
        }
        return held;
      });
      if (result === held) {
        held = undefined;
      }
      return result;
    } finally {
      // A rejected source check or failed close leaves the image with us.
      held?.release();
    }
  }, notify, undefined, picture => picture.release());
}
