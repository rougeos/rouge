// The pages of the PDF a Quick Look panel shows (T102, T1062): the first page first, then the pages
// near what is in view, then the thumbnails near those in view, one at a time, each decoded by the
// base system's confined helper (`readPicture`). As with a picture (useQuickLookPicture.ts), a showing
// is one life of the hook: the panel keys the part that calls it by the item's id.
//
// The file is opened once and stays open for the showing, so every page is of one file. An open file
// keeps its drive from being ejected: a caller that ejects one removes the panel first.
import type { OpenFile } from "@rouge-kit/fs";
import { readPicture, type PictureResult } from "@rouge-kit/pictures";
import { controller, useDisplayScale, type DecodedImage, type ImageErrorKind } from "@rouge-kit/react";
import { useEffect, useRef, useState } from "react";
import type { QuickLookItem } from "./quickLook.tsx";
import { LARGEST_THUMBNAIL } from "./pageLayout.ts";
import { LARGEST_PAGE } from "./quickLookSize.ts";
import { FAILURES, isUnchanged, statOf, type PictureSize } from "./useQuickLookPicture.ts";

//
// Types.
//

/** Why a page, or the whole file, is not shown. `locked`: it needs a password. */
export type QuickLookPageFailure = ImageErrorKind | "locked";

/** A page that was read. One that is not in `pages` is waited for. */
export type QuickLookPage =
  | { readonly kind: "picture"; readonly pixels: DecodedImage; /** In points. */ readonly size: PictureSize }
  | { readonly kind: "failure"; readonly failure: QuickLookPageFailure };

/** Page numbers, counted from 1, both ends included. */
export interface QuickLookPageRange {
  readonly first: number;
  readonly last: number;
}

export interface QuickLookPagesController {
  /** How many pages there are, once the first one is read. */
  readonly count: number | undefined;
  /** The first page's size in points. The size of a page not read yet is not known: this one stands
   *  for it. */
  readonly shape: PictureSize | undefined;
  /** By number, the size in points of each page that was read, or its thumbnail. Kept when the
   *  pictures are let go, so that no page changes its height again. */
  readonly shapes: ReadonlyMap<number, PictureSize>;
  /** By number. Only the pages near what is in view are kept. */
  readonly pages: ReadonlyMap<number, QuickLookPage>;
  /** The small pictures of the pages, by number, as `pages`: those that could be read, while
   *  thumbnails are asked for. */
  readonly thumbnails: ReadonlyMap<number, DecodedImage>;
  /** Why nothing of the file is shown. */
  readonly failure: QuickLookPageFailure | undefined;
}

/** The pages of one open file, being read until `end`. */
export interface QuickLookPagesReading {
  /** What is in view now, of the pages and of their thumbnails where they show. What is being read
   *  and is no longer near it is given up, and a thumbnail also for a page in view. */
  readonly look: (inView: QuickLookPageRange, thumbnailsInView: QuickLookPageRange | undefined) => void;
  readonly end: () => void;
}

/** What is read next. */
interface Wanted {
  readonly page: number;
  readonly isThumbnail: boolean;
}

//
// Constants.
//

const WAITING: QuickLookPagesController = { count: undefined, shape: undefined, shapes: new Map(), pages: new Map(), thumbnails: new Map(), failure: undefined };

/** Thumbnails read before and after those in view, and how far from them one is kept. At two pixels
 *  to a point one takes 110 KB, so those kept are about 5 MB. */
const THUMBNAILS_AROUND = 4;
const THUMBNAILS_KEPT = 20;

/** The most memory the pages of a showing take, the one being read included and their thumbnails
 *  not. The app may hold 256 MiB of pictures in all (`decodedImage`). */
export const PAGES_LIMIT = 48 * 1024 * 1024;

const BYTES_PER_PIXEL = 4;

/** The sharpest a page is decoded, in pixels to a point: a third of the limit for the largest page,
 *  so that there is always room for the one in view and one on each side. */
const SHARPEST = Math.sqrt(PAGES_LIMIT / 3 / (LARGEST_PAGE.width * LARGEST_PAGE.height * BYTES_PER_PIXEL));

//
// Controller.
//

export const useQuickLookPages = controller(function useQuickLookPages(
  item: QuickLookItem, inView: QuickLookPageRange, thumbnailsInView: QuickLookPageRange | undefined,
): QuickLookPagesController {
  return usePagesReadBy(item, inView, thumbnailsInView, readPicture);
});

/** The controller with another reader in place of the system's: for the tests, and for a canvas,
 *  which have no picture helper. */
export function usePagesReadBy(
  item: QuickLookItem, inView: QuickLookPageRange, thumbnailsInView: QuickLookPageRange | undefined, read: typeof readPicture,
): QuickLookPagesController {
  const [state, setState] = useState(WAITING);
  const reading = useRef<QuickLookPagesReading>(undefined);
  const scale = useRef(1);
  scale.current = useDisplayScale();

  useEffect(() => {
    setState(WAITING);
    const pages = readPages(item, read, () => scale.current, setState);
    reading.current = pages;
    return () => pages.end();
    // Once a showing: a render with the same id opens nothing again.
  }, [item.id]);

  // After the effect above, so that a new showing is told too.
  useEffect(() => reading.current?.look(inView, thumbnailsInView), [item.id, inView.first, inView.last, thumbnailsInView?.first, thumbnailsInView?.last]);

  return state;
}

/** Opens the file and reads its pages until `end`, which closes it and lets every page go. `onChange`
 *  is told each time there is something else to show, and nothing after `end`. */
export function readPages(item: QuickLookItem, read: typeof readPicture, scale: () => number, onChange: (state: QuickLookPagesController) => void): QuickLookPagesReading {
  const showing = new AbortController();
  const { signal } = showing;
  const pages = new Map<number, QuickLookPage>();
  let { count, shape, failure } = WAITING;
  const shapes = new Map<number, PictureSize>();
  const thumbnails = new Map<number, DecodedImage>();
  const withoutThumbnail = new Set<number>();
  let view: QuickLookPageRange = { first: 1, last: 1 };
  let thumbnailsView: QuickLookPageRange | undefined;
  let current: (Wanted & { readonly cancel: AbortController }) | undefined;
  let wake = () => {};

  const distance = (page: number) => Math.max(view.first - page, page - view.last, 0);

  /** The pages to have, the most wanted first: those in view, then those around them. */
  const wanted = (of: number) => {
    const all: number[] = [];
    for (let page = Math.max(1, view.first); page <= Math.min(view.last, of); page++) {
      all.push(page);
    }
    return [...all, view.last + 1, view.first - 1, view.last + 2].filter(page => page >= 1 && page <= of);
  };

  const isNearThumbnails = (page: number, by: number) =>
    thumbnailsView !== undefined && page >= thumbnailsView.first - by && page <= thumbnailsView.last + by;

  const tell = () => {
    if (!signal.aborted) {
      onChange({ count, shape, shapes: new Map(shapes), failure, pages: new Map(pages), thumbnails: new Map(thumbnails) });
    }
  };

  /** Told before they are let go, so that nothing is drawn with a page that has gone. */
  const drop = (gone: readonly number[], goneThumbnails: readonly number[] = []) => {
    const pictures = gone.map(page => pages.get(page));
    const small = goneThumbnails.map(page => thumbnails.get(page));
    gone.forEach(page => pages.delete(page));
    goneThumbnails.forEach(page => thumbnails.delete(page));
    tell();
    pictures.forEach(page => page?.kind === "picture" && page.pixels.release());
    small.forEach(pixels => pixels?.release());
  };

  const dropAll = () => {
    withoutThumbnail.clear();
    shapes.clear();
    drop([...pages.keys()], [...thumbnails.keys()]);
  };

  const fail = (why: QuickLookPageFailure) => {
    failure = why;
    dropAll();
  };

  const kept = () => [...pages].flatMap(([page, is]) => is.kind === "picture" ? [{ page, bytes: is.pixels.width * is.pixels.height * BYTES_PER_PIXEL }] : []);

  /** Lets pages go, the farthest first, until `page` can be read at `bytes`: only ones farther from
   *  the view than it is. False: there is no room. */
  const makeRoom = (page: number, bytes: number) => {
    const all = kept().sort((a, b) => distance(a.page) - distance(b.page));
    let held = all.reduce((sum, each) => sum + each.bytes, 0);
    const gone: number[] = [];
    while (held + bytes > PAGES_LIMIT) {
      const farthest = all.pop();
      if (!farthest || distance(farthest.page) <= distance(page)) {
        return false;
      }
      held -= farthest.bytes;
      gone.push(farthest.page);
    }
    if (gone.length > 0) {
      drop(gone);
    }
    return true;
  };

  const box = (largest: PictureSize) => {
    const sharpness = Math.min(scale(), SHARPEST);
    return { width: Math.floor(largest.width * sharpness), height: Math.floor(largest.height * sharpness) };
  };

  const nextThumbnail = (of: number) => {
    if (!thumbnailsView) {
      return undefined;
    }
    const all: number[] = [];
    for (let page = thumbnailsView.first; page <= thumbnailsView.last + THUMBNAILS_AROUND; page++) {
      all.push(page);
    }
    for (let page = thumbnailsView.first - 1; page >= thumbnailsView.first - THUMBNAILS_AROUND; page--) {
      all.push(page);
    }
    return all.find(page => page >= 1 && page <= of && !thumbnails.has(page) && !withoutThumbnail.has(page));
  };

  const next = (): Wanted | undefined => {
    if (count === undefined) {
      return { page: 1, isThumbnail: false };
    }
    const { width, height } = box(LARGEST_PAGE);
    const page = wanted(count).find(each => !pages.has(each));
    if (page !== undefined && makeRoom(page, width * height * BYTES_PER_PIXEL)) {
      return { page, isThumbnail: false };
    }
    const small = nextThumbnail(count);
    return small === undefined ? undefined : { page: small, isThumbnail: true };
  };

  /** One that cannot be read stays a blank sheet: its page says why. */
  const takeThumbnail = (page: number, result: PictureResult) => {
    if (result.kind === "canceled") {
      return;
    }
    if (result.kind === "picture") {
      shapes.set(page, result.original);
      thumbnails.set(page, result.image);
      drop([], [...thumbnails.keys()].filter(each => thumbnailsView && !isNearThumbnails(each, THUMBNAILS_KEPT)));
      return;
    }
    withoutThumbnail.add(page);
  };

  const take = (page: number, result: PictureResult) => {
    if (result.kind === "canceled") {
      return;
    }
    if (result.kind === "picture" && result.page === page) {
      count = result.pages;
      shape ??= result.original;
      shapes.set(page, result.original);
      pages.set(page, { kind: "picture", pixels: result.image, size: result.original });
      tell();
      return;
    }
    if (result.kind === "picture") {
      result.image.release();
    }
    const beyond = kept().filter(each => distance(each.page) > 0).map(each => each.page);
    if (result.kind === "noRoom" && beyond.length > 0) {
      // The app holds too much, whoever holds it: the page is asked for again without these.
      drop(beyond);
      return;
    }
    if (result.kind === "noSuchPage" && page > 1 && result.pages > 0 && result.pages < page) {
      count = result.pages;
      drop([...pages.keys()].filter(each => each > result.pages));
      return;
    }
    const why = result.kind === "locked" ? "locked" : result.kind === "picture" ? "unreadable" : FAILURES[result.kind];
    if (count === undefined) {
      fail(why);
      return;
    }
    pages.set(page, { kind: "failure", failure: why });
    tell();
  };

  const readAll = async (file: OpenFile) => {
    let version = await statOf(file);
    if (!version.isFile()) {
      fail("unreadable");
      return;
    }
    let hasChanged = false;
    while (!signal.aborted && failure === undefined) {
      const wants = next();
      if (!wants) {
        await new Promise<void>(resolve => { wake = resolve; });
        continue;
      }
      const { page, isThumbnail } = wants;
      const size = box(isThumbnail ? LARGEST_THUMBNAIL : LARGEST_PAGE);
      const cancel = new AbortController();
      current = { page, isThumbnail, cancel };
      const result = await read({ file, page, size, fit: "contain", formats: ["pdf"], isBackground: false, signal: cancel.signal });
      current = undefined;
      const after = await statOf(file).catch(() => undefined);
      if (signal.aborted || !after || !isUnchanged(version, after)) {
        if (result.kind === "picture") {
          result.image.release();
        }
        if (signal.aborted) {
          return;
        }
        // What was read may be of two contents. Everything is read once more; a file that changes
        // again before a page of it is read is given up, until the caller gives the item another id.
        if (!after || hasChanged) {
          fail("unreadable");
          return;
        }
        hasChanged = true;
        version = after;
        dropAll();
        continue;
      }
      if (result.kind !== "canceled") {
        hasChanged = false;
      }
      if (isThumbnail) {
        takeThumbnail(page, result);
      } else {
        take(page, result);
      }
    }
  };

  const run = async () => {
    const file = await item.open(signal);
    try {
      if (!signal.aborted) {
        await readAll(file);
      }
    } finally {
      await file.close();
    }
  };

  run().catch((error: NodeJS.ErrnoException) => {
    if (!signal.aborted) {
      fail(error?.code === "ENOENT" ? "notFound" : "unreadable");
    }
  });

  return {
    look: (inView, thumbnailsInView) => {
      view = inView;
      thumbnailsView = thumbnailsInView;
      if (current && count !== undefined) {
        const isWanted = current.isThumbnail
          ? isNearThumbnails(current.page, THUMBNAILS_AROUND) && wanted(count).every(page => pages.has(page) || distance(page) > 0)
          : wanted(count).includes(current.page);
        if (!isWanted) {
          current.cancel.abort();
        }
      }
      wake();
    },
    end: () => {
      showing.abort();
      current?.cancel.abort();
      wake();
      dropAll();
    },
  };
}
