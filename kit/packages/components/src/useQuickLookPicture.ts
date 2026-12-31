// The picture of the file a Quick Look panel shows: opened, decoded by the base system's confined
// helper (`readPicture`, T681) and closed here, off the panel's own code, so that a canvas entry or a
// test puts a picture of its own in its place (`fake(useQuickLookPicture, …)`;
// kit/docs/app-structure.md). A showing is one life of the hook: the panel keys the part that calls
// it by the item's id, so a file or a picture that comes late has nowhere to go, and here it is only
// let go.
import type { OpenFile } from "@rouge-kit/fs";
import { PICTURE_FORMATS, readPicture, type PictureResult } from "@rouge-kit/pictures";
import { controller, useDisplayScale, type DecodedImage, type ImageErrorKind } from "@rouge-kit/react";
import { fstat, type BigIntStats } from "node:fs";
import { useEffect, useRef, useState } from "react";
import type { QuickLookItem } from "./quickLook.tsx";

//
// Types.
//

/** The file's own picture: pixels decoded for the panel's size, with the size of the file's picture.
 *  The object is kept between renders, since another one is another picture (docs/images.md). */
export interface QuickLookPicture {
  readonly pixels: DecodedImage;
  readonly originalSize: PictureSize;
}

/** In pixels. */
export interface PictureSize {
  readonly width: number;
  readonly height: number;
}

export interface QuickLookPictureController {
  /** The file's own picture, once it is decoded. */
  readonly picture: QuickLookPicture | undefined;
  /** Why there is none. */
  readonly failure: ImageErrorKind | undefined;
}

//
// Constants.
//

const WAITING: QuickLookPictureController = { picture: undefined, failure: undefined };

/** The panel's picture area, in points (`Stage`, quickLookContent.tsx). */
const AREA = { width: 520, height: 325 };

/** Pictures alone: whether the panel shows a PDF's first page is for its design round (T650). */
const FORMATS = PICTURE_FORMATS.filter(format => format !== "pdf");

/** What the panel says for each answer that is no picture. */
export const FAILURES: Readonly<Record<Exclude<PictureResult["kind"], "picture" | "canceled">, ImageErrorKind>> = {
  unsupported: "unsupported",
  damaged: "corrupt",
  tooLarge: "tooLarge",
  locked: "unreadable",
  noSuchPage: "unreadable",
  noRoom: "unreadable",
  outOfTime: "unreadable",
  failed: "unreadable",
};

//
// Controller.
//

export const useQuickLookPicture = controller(function useQuickLookPicture(item: QuickLookItem): QuickLookPictureController {
  return usePictureReadBy(item, readPicture);
});

/** The controller with another reader in place of the system's: for the tests alone, which have no
 *  picture helper. */
export function usePictureReadBy(item: QuickLookItem, read: typeof readPicture): QuickLookPictureController {
  const [state, setState] = useState(WAITING);
  // Of the display the panel is on when its file is open. The file is opened once a showing, so a
  // window moved to a sharper display has the sharper picture from the next showing on.
  const scale = useRef(1);
  scale.current = useDisplayScale();

  useEffect(() => {
    const showing = new AbortController();
    const { signal } = showing;
    let shown: DecodedImage | undefined;
    // An effect that runs again (a boundary that waited) has let the picture before go.
    setState(WAITING);
    readItem(item, signal, file => read({
      file,
      size: { width: AREA.width * scale.current, height: AREA.height * scale.current },
      fit: "contain",
      formats: FORMATS,
      isBackground: false,
      signal,
    })).then(
      next => {
        if (signal.aborted) {
          next.picture?.pixels.release();
          return;
        }
        shown = next.picture?.pixels;
        setState(next);
      },
      (error: NodeJS.ErrnoException) => {
        if (!signal.aborted) {
          setState(failed(error?.code === "ENOENT" ? "notFound" : "unreadable"));
        }
      },
    );
    return () => {
      showing.abort();
      shown?.release();
    };
    // Once a showing: a render with the same id reads nothing again.
  }, [item.id]);

  return state;
}

/** Opens the file, decodes it and closes it, whatever happens in between. A file that changes while
 *  it is decoded is decoded once more: what came of the first may be half of each. One that changes
 *  again is given up, until the caller gives the item another id. */
async function readItem(item: QuickLookItem, signal: AbortSignal, decode: (file: OpenFile) => Promise<PictureResult>): Promise<QuickLookPictureController> {
  // Not opened for a kind that has no picture.
  if (!item.kind.startsWith("image/")) {
    return failed("unsupported");
  }
  const file = await item.open(signal);
  try {
    signal.throwIfAborted();
    let before = await statOf(file);
    // Not a reading for a showing that has ended meanwhile.
    signal.throwIfAborted();
    if (!before.isFile()) {
      return failed("unreadable");
    }
    for (let tries = 0; tries < 2; tries++) {
      const result = await decode(file);
      const after = await statOf(file);
      if (signal.aborted || isUnchanged(before, after)) {
        return shownFor(result);
      }
      if (result.kind === "picture") {
        result.image.release();
      }
      before = after;
    }
    return failed("unreadable");
  } finally {
    await file.close();
  }
}

function shownFor(result: PictureResult): QuickLookPictureController {
  if (result.kind === "picture") {
    return { picture: { pixels: result.image, originalSize: result.original }, failure: undefined };
  }
  return result.kind === "canceled" ? WAITING : failed(FAILURES[result.kind]);
}

const failed = (failure: ImageErrorKind): QuickLookPictureController => ({ picture: undefined, failure });

export const isUnchanged = (a: Pick<BigIntStats, "size" | "mtimeNs" | "ctimeNs">, b: BigIntStats) => a.size === b.size && a.mtimeNs === b.mtimeNs && a.ctimeNs === b.ctimeNs;

export const statOf = (file: OpenFile) => new Promise<BigIntStats>((resolve, reject) => {
  fstat(file.fd, { bigint: true }, (error, stats) => error ? reject(error) : resolve(stats));
});
