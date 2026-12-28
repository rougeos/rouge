// The sizes of a Quick Look panel: every number of the design round (T650) in one place. The panel
// takes the shape of what it shows, inside a largest area and inside the room its window has.

//
// Types.
//

/** The two looks the round compares (T650), until the owner has chosen: `flush`, the picture to the
 *  panel's edges; `inset`, the picture inside the window's material. */
export type QuickLookLook = "flush" | "inset";

/** In points. */
export interface Size {
  readonly width: number;
  readonly height: number;
}

export interface QuickLookSizes {
  readonly panel: Size;
  /** The fitted picture, in points. */
  readonly picture: Size;
}

export interface QuickLookPagesSizes {
  readonly panel: Size;
  /** The place of each page, whatever its own shape. */
  readonly page: Size;
  /** How much of the column is seen at once. */
  readonly height: number;
}

//
// Constants.
//

/** The largest a picture is drawn, whatever the look: also what it is decoded for, so that a resize
 *  decodes nothing again. */
export const LARGEST_PICTURE: Size = { width: 520, height: 400 };

/** The largest a page of a PDF is drawn: also what it is decoded for. As wide as a picture, so that
 *  text can be read; the column scrolls. */
export const LARGEST_PAGE: Size = { width: 520, height: 1040 };

/** Between two pages. Around them there is none but what the panel has around its content (the owner,
 *  2026-12-28: "We don't space around the PDF more than the panel itself already provides"). */
export const PAGE_GAP = 8;

/** The thumbnails of a PDF's pages, beside the pages as a window's sidebar is. */
export const THUMBNAILS_WIDTH = 104;

/** The largest a thumbnail is drawn: also what it is decoded for. */
export const LARGEST_THUMBNAIL: Size = { width: 72, height: 96 };

/** The narrowest panel: room for the close control and a name. */
const SMALLEST_WIDTH = 260;

/** What a file with no picture has in the picture's place: its icon and the reason. */
const NOTICE: Size = { width: 360, height: 200 };

/** The material round an inset picture, at its sides and under it (`Stage`, quickLookContent.tsx). */
const INSET = 8;

/** The standard title bar without a toolbar (WindowFrame). */
export const BAR_HEIGHT = 38;

//
// Functions.
//

/** The sizes for a picture of `shape` in `room`, the size of the place the panel is centered in.
 *  `isWhole`: `shape` is the picture's own size, which it is never drawn larger than (one pixel, one
 *  point); a thumbnail has the shape alone. No shape: a file with no picture. */
export function quickLookSizes(look: QuickLookLook, room: Size, shape: Size | undefined, isWhole: boolean): QuickLookSizes {
  const beside = look === "inset" ? 2 * INSET : 0;
  const above = BAR_HEIGHT + (look === "inset" ? INSET : 0);
  const largest = {
    width: Math.max(1, Math.min(LARGEST_PICTURE.width, room.width - beside)),
    height: Math.max(1, Math.min(LARGEST_PICTURE.height, room.height - above)),
  };
  const { width, height } = shape ?? NOTICE;
  const scale = Math.min(largest.width / width, largest.height / height, shape && !isWhole ? Infinity : 1);
  const picture = { width: Math.max(1, Math.round(width * scale)), height: Math.max(1, Math.round(height * scale)) };
  return {
    picture,
    panel: { width: Math.max(Math.min(SMALLEST_WIDTH, room.width), picture.width + beside), height: picture.height + above },
  };
}

/** `shape` fitted in a thumbnail's largest size. */
export function thumbnailSize(shape: Size): Size {
  const scale = Math.min(LARGEST_THUMBNAIL.width / shape.width, LARGEST_THUMBNAIL.height / shape.height);
  return { width: Math.max(1, Math.round(shape.width * scale)), height: Math.max(1, Math.round(shape.height * scale)) };
}

/** The sizes for a PDF of `count` pages, the first one of `shape`, in `room`: the panel is as tall as
 *  the pages, or as the room where they do not fit. It is wider by the thumbnails, where they show. */
export function quickLookPagesSizes(look: QuickLookLook, room: Size, shape: Size, count: number, hasThumbnails: boolean): QuickLookPagesSizes {
  const beside = (look === "inset" ? 2 * INSET : 0) + (hasThumbnails ? THUMBNAILS_WIDTH - (look === "inset" ? INSET : 0) : 0);
  const above = BAR_HEIGHT + (look === "inset" ? INSET : 0);
  const scale = Math.min(Math.max(1, Math.min(LARGEST_PAGE.width, room.width - beside)) / shape.width, LARGEST_PAGE.height / shape.height);
  const page = { width: Math.max(1, Math.round(shape.width * scale)), height: Math.max(1, Math.round(shape.height * scale)) };
  const height = Math.max(1, Math.min(room.height - above, count * (page.height + PAGE_GAP) - PAGE_GAP));
  return { page, height, panel: { width: Math.max(Math.min(SMALLEST_WIDTH, room.width), page.width + beside), height: height + above } };
}
