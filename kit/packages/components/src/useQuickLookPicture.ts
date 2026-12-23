// The picture of the file a Quick Look panel shows: opened, read and closed here, off the panel's
// own code, so that a canvas entry or a test puts a picture of its own in its place
// (`fake(useQuickLookPicture, …)`; kit/docs/app-structure.md). A showing is one life of the hook:
// the panel keys the part that calls it by the item's id, so a file that comes late has nowhere
// to go, and here it is only closed.
//
// The bytes are decoded by `Image`, in this process, until the base system's confined decoder is
// there (T675) and its pixels reach an `Image` (T642). Before that, the panel is not for files that
// the person did not make.
import { controller, type ImageErrorKind } from "@rouge-kit/react";
import { useEffect, useState } from "react";
import type { QuickLookItem } from "./quickLook.tsx";

//
// Types.
//

/** A picture as `Image` takes it: the bytes of a picture file. The object is kept between renders,
 *  since another array is another picture (docs/images.md). */
export interface QuickLookPicture {
  readonly bytes: Uint8Array;
}

export interface QuickLookPictureController {
  /** The file's own picture, once it is read. */
  readonly picture: QuickLookPicture | undefined;
  /** Why there is none. */
  readonly failure: ImageErrorKind | undefined;
}

//
// Constants.
//

const WAITING: QuickLookPictureController = { picture: undefined, failure: undefined };

/** The size over which `Image` refuses a file: nothing larger is read. */
const MAX_BYTES = 256 * 1024 * 1024;

//
// Controller.
//

export const useQuickLookPicture = controller(function useQuickLookPicture(item: QuickLookItem): QuickLookPictureController {
  const [state, setState] = useState(WAITING);

  useEffect(() => {
    const showing = new AbortController();
    readPicture(item, showing.signal).then(
      next => {
        if (!showing.signal.aborted) {
          setState(next);
        }
      },
      (error: NodeJS.ErrnoException) => {
        if (!showing.signal.aborted) {
          setState({ picture: undefined, failure: error?.code === "ENOENT" ? "notFound" : "unreadable" });
        }
      },
    );
    return () => showing.abort();
    // Once a showing: a render with the same id reads nothing again.
  }, [item.id]);

  return state;
});

/** Opens the file, reads it and closes it, whatever happens in between; once the showing is over,
 *  nothing more is read. */
async function readPicture(item: QuickLookItem, signal: AbortSignal): Promise<QuickLookPictureController> {
  // Not opened for a kind that has no picture: a film would be read whole to be refused.
  if (!item.kind.startsWith("image/")) {
    return { picture: undefined, failure: "unsupported" };
  }
  const file = await item.open();
  try {
    signal.throwIfAborted();
    const stat = await file.stat();
    if (!stat.isFile()) {
      return { picture: undefined, failure: "unreadable" };
    }
    if (stat.size > MAX_BYTES) {
      return { picture: undefined, failure: "tooLarge" };
    }
    return { picture: { bytes: await file.readFile({ signal }) }, failure: undefined };
  } finally {
    await file.close();
  }
}
