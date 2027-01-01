// The pages of a PDF, read as a reader of it needs them (T102, T1062, T2816): the first page first,
// then the pages near what is in view, then the thumbnails near those in view, one at a time, each
// decoded by the base system's confined helper (`readPicture`). One showing of one document is one life
// of the hook: it is known by `source.id`, and a render with the same id opens nothing again. Quick
// Look reads with it, and so does an app's own reader, from a file it opens its own way.
//
// What is kept: the pages in view and near them, within `PAGES_LIMIT`, and the thumbnails near those in
// view. All else is let go, and what is being read and no longer wanted is canceled.
//
// Zoom: with another `zoom` the pages in view are read again at that sharpness, and then those near
// them; each page keeps its picture until the new one is there. No page is decoded over a third of
// the limit (about 4 million pixels), however far the zoom: from there on its picture is drawn larger
// than it was decoded, and is softer for it.
//
// The file is opened once and stays open for the showing, so every page is of one file. An open file
// keeps its drive from being ejected: a caller that ejects one ends the showing first.
import type { OpenFile } from "@rouge-kit/fs";
import { readPicture, type PictureResult } from "@rouge-kit/pictures";
import { controller, useDisplayScale, type DecodedImage, type ImageErrorKind } from "@rouge-kit/react";
import type { BigIntStats } from "node:fs";
import { useEffect, useRef, useState } from "react";
import { LARGEST_THUMBNAIL, type PageRange, type PageShape } from "./pageLayout.ts";
import { FAILURES, isUnchanged, statOf, type PictureSize } from "./useQuickLookPicture.ts";

//
// Types.
//

/** What to read, given by the caller. */
export interface PageSource {
  /** Another document, or the same one changed, has another id. */
  readonly id: string;
  /** Opens it for reading. The reader closes what it is given, once, when the showing ends. */
  readonly open: (signal: AbortSignal) => Promise<OpenFile>;
  /** The file as the caller knows it (`fstat` with `bigint`), for a reader that keeps to the version
   *  it opened: where what is read is of another file or another version, the whole document fails as
   *  `changed`. It is looked at when the file is opened and after every read. Left out, a file that
   *  changes is read again. It is taken with the `id`: another one needs another id. */
  readonly expected?: Pick<BigIntStats, "dev" | "ino" | "size" | "mtimeNs" | "ctimeNs">;
}

export interface DocumentPagesOptions {
  /** The largest a page is drawn at 100%, in points: a page is decoded to fit in it. */
  readonly largestPage: PageShape;
  /** The zoom the pages are shown at, once it is at rest: 1 where it is left out. */
  readonly zoom?: number;
}

/** Why a page, or the whole file, is not shown. `locked`: it needs a password. */
export type DocumentPageFailure = ImageErrorKind | "locked" | "changed";

/** A page that was read. One that is not in `pages` is waited for. */
export type DocumentPage =
  | { readonly kind: "picture"; readonly pixels: DecodedImage; /** In points. */ readonly size: PictureSize }
  | { readonly kind: "failure"; readonly failure: DocumentPageFailure };

export interface DocumentPagesController {
  /** How many pages there are, once the first one is read. */
  readonly count: number | undefined;
  /** The first page's size in points. The size of a page not read yet is not known: this one stands
   *  for it. */
  readonly shape: PictureSize | undefined;
  /** By number, the size in points of each page that was read, or its thumbnail. Kept when the
   *  pictures are let go, so that no page changes its height again. */
  readonly shapes: ReadonlyMap<number, PictureSize>;
  /** By number. Only the pages near what is in view are kept. */
  readonly pages: ReadonlyMap<number, DocumentPage>;
  /** The small pictures of the pages, by number, as `pages`: those that could be read, while
   *  thumbnails are asked for. */
  readonly thumbnails: ReadonlyMap<number, DecodedImage>;
  /** Why nothing of the file is shown. */
  readonly failure: DocumentPageFailure | undefined;
}

/** The pages of one open file, being read until `end`. */
export interface DocumentPagesReading {
  /** What is in view now, of the pages and of their thumbnails where they show. What is being read
   *  and is no longer near it is given up, and a thumbnail also for a page in view. */
  readonly look: (inView: PageRange, thumbnailsInView: PageRange | undefined) => void;
  readonly end: () => void;
}

/** What is read next, and at how many pixels a point of `largestPage`. */
interface Wanted {
  readonly page: number;
  readonly isThumbnail: boolean;
  readonly sharpness: number;
}

//
// Constants.
//

const WAITING: DocumentPagesController = { count: undefined, shape: undefined, shapes: new Map(), pages: new Map(), thumbnails: new Map(), failure: undefined };

/** Thumbnails read before and after those in view, and how far from them one is kept. At two pixels
 *  to a point one takes 110 KB, so those kept are about 5 MB. */
const THUMBNAILS_AROUND = 4;
const THUMBNAILS_KEPT = 20;

/** The most memory the pages of a showing take, the one being read included and their thumbnails
 *  not. The app may hold 256 MiB of pictures in all (`decodedImage`). */
export const PAGES_LIMIT = 48 * 1024 * 1024;

const BYTES_PER_PIXEL = 4;

/** A page takes no more than this share of the limit, so that there is room for the one in view and
 *  one on each side, or for one in view, what it is read again at, and its neighbour. */
const PAGE_SHARE = 3;

/** The longest side the helper decodes. */
const LONGEST_SIDE = 8192;

/** Sharpnesses nearer than this, relative, are one: a zoom told twice is not read twice. */
const SAME_SHARPNESS = 0.01;

//
// Controller.
//

export const useDocumentPages = controller(function useDocumentPages(
  source: PageSource, inView: PageRange, thumbnailsInView: PageRange | undefined, options: DocumentPagesOptions,
): DocumentPagesController {
  return useDocumentPagesReadBy(source, inView, thumbnailsInView, readPicture, options);
});

/** The controller with another reader in place of the system's: for the tests, and for a canvas,
 *  which have no picture helper. */
export function useDocumentPagesReadBy(
  source: PageSource, inView: PageRange, thumbnailsInView: PageRange | undefined, read: typeof readPicture, options: DocumentPagesOptions,
): DocumentPagesController {
  const [state, setState] = useState(WAITING);
  const reading = useRef<DocumentPagesReading>(undefined);
  const display = useDisplayScale();
  const scales = useRef({ display, zoom: options.zoom ?? 1 });
  scales.current = { display, zoom: options.zoom ?? 1 };

  useEffect(() => {
    setState(WAITING);
    const pages = readDocumentPages(source, read, () => scales.current.display, setState, options.largestPage, () => scales.current.zoom);
    reading.current = pages;
    return () => pages.end();
    // Once a showing: a render with the same id opens nothing again.
  }, [source.id]);

  // After the effect above, so that a new showing is told too.
  useEffect(() => reading.current?.look(inView, thumbnailsInView), [source.id, inView.first, inView.last, thumbnailsInView?.first, thumbnailsInView?.last, scales.current.zoom, display]);

  return state;
}

/** Opens the file and reads its pages until `end`, which closes it and lets every page go. `onChange`
 *  is told each time there is something else to show, and nothing after `end`. */
export function readDocumentPages(
  source: PageSource, read: typeof readPicture, scale: () => number, onChange: (state: DocumentPagesController) => void,
  largestPage: PageShape, zoom: () => number = () => 1,
): DocumentPagesReading {
  const showing = new AbortController();
  const { signal } = showing;
  const pages = new Map<number, DocumentPage>();
  /** Of each page with a picture, the sharpness it was asked at last. */
  const askedAt = new Map<number, number>();
  let { count, shape, failure } = WAITING;
  const shapes = new Map<number, PictureSize>();
  const thumbnails = new Map<number, DecodedImage>();
  const withoutThumbnail = new Set<number>();
  let view: PageRange = { first: 1, last: 1 };
  let thumbnailsView: PageRange | undefined;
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
      // The first page's shape stands for the others: also where it is another page's, when the first
      // cannot be read.
      const told = new Map(shapes);
      if (shape && !told.has(1)) told.set(1, shape);
      onChange({ count, shape, shapes: told, failure, pages: new Map(pages), thumbnails: new Map(thumbnails) });
    }
  };

  /** Told before they are let go, so that nothing is drawn with a page that has gone. */
  const drop = (gone: readonly number[], goneThumbnails: readonly number[] = []) => {
    const pictures = gone.map(page => pages.get(page));
    const small = goneThumbnails.map(page => thumbnails.get(page));
    gone.forEach(page => { pages.delete(page); askedAt.delete(page); });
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

  const fail = (why: DocumentPageFailure) => {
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

  /** A page's own size fitted in the largest, or the largest while it is not known. */
  const drawnSize = (page: number) => {
    const own = shapes.get(page);
    if (!own) {
      return largestPage;
    }
    const fit = Math.min(largestPage.width / own.width, largestPage.height / own.height);
    return { width: own.width * fit, height: own.height * fit };
  };

  /** Pixels to a point for a page: as the display and the zoom have it, within a page's share of the
   *  limit. */
  const sharpnessFor = (page: number) => {
    const { width, height } = drawnSize(page);
    return Math.min(scale() * zoom(), Math.sqrt(PAGES_LIMIT / PAGE_SHARE / (width * height * BYTES_PER_PIXEL)));
  };

  const box = (size: PageShape, sharpness: number) => ({
    width: Math.min(LONGEST_SIDE, Math.floor(size.width * sharpness)),
    height: Math.min(LONGEST_SIDE, Math.floor(size.height * sharpness)),
  });

  /** Whether the page's picture was asked at another sharpness than it is wanted at now. */
  const isStale = (page: number) => {
    const was = askedAt.get(page);
    return was !== undefined && Math.abs(sharpnessFor(page) / was - 1) > SAME_SHARPNESS;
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
      return { page: 1, isThumbnail: false, sharpness: sharpnessFor(1) };
    }
    for (const page of wanted(count)) {
      const isNew = !pages.has(page);
      if (!isNew && !isStale(page)) {
        continue;
      }
      const sharpness = sharpnessFor(page);
      const { width, height } = box(drawnSize(page), sharpness);
      // A page being read again is held meanwhile, and counted.
      if (makeRoom(page, width * height * BYTES_PER_PIXEL)) {
        return { page, isThumbnail: false, sharpness };
      }
      // No room for a missing page: none for those after it either. One that has a picture keeps it.
      if (isNew) {
        break;
      }
    }
    const small = nextThumbnail(count);
    return small === undefined ? undefined : { page: small, isThumbnail: true, sharpness: Math.min(scale(), Math.sqrt(PAGES_LIMIT / PAGE_SHARE / (LARGEST_THUMBNAIL.width * LARGEST_THUMBNAIL.height * BYTES_PER_PIXEL))) };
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

  const take = (page: number, sharpness: number, result: PictureResult) => {
    if (result.kind === "canceled") {
      return;
    }
    if (result.kind === "picture" && result.page === page) {
      count = result.pages;
      shape ??= result.original;
      shapes.set(page, result.original);
      const old = pages.get(page);
      pages.set(page, { kind: "picture", pixels: result.image, size: result.original });
      askedAt.set(page, sharpness);
      // Told before the one it had is let go, as in `drop`.
      tell();
      if (old?.kind === "picture") {
        old.pixels.release();
      }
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
    if (pages.get(page)?.kind === "picture" && result.kind !== "noSuchPage") {
      // It has a picture: that one stands, and this sharpness is not asked again.
      askedAt.set(page, sharpness);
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

  /** Whether this is not the file, or not the version of it, that the caller expects. */
  const isOther = (is: BigIntStats) => {
    const { expected } = source;
    return expected !== undefined && (is.dev !== expected.dev || is.ino !== expected.ino || !isUnchanged(expected, is));
  };

  const readAll = async (file: OpenFile) => {
    let version = await statOf(file);
    if (!version.isFile()) {
      fail("unreadable");
      return;
    }
    if (isOther(version)) {
      fail("changed");
      return;
    }
    let hasChanged = false;
    while (!signal.aborted && failure === undefined) {
      const wants = next();
      if (!wants) {
        await new Promise<void>(resolve => { wake = resolve; });
        continue;
      }
      const { page, isThumbnail, sharpness } = wants;
      const size = box(isThumbnail ? LARGEST_THUMBNAIL : drawnSize(page), sharpness);
      const cancel = new AbortController();
      current = { page, isThumbnail, sharpness, cancel };
      const result = await read({ file, page, size, fit: "contain", formats: ["pdf"], isBackground: false, signal: cancel.signal });
      current = undefined;
      const after = await statOf(file).catch(() => undefined);
      if (!signal.aborted && after && isOther(after)) {
        if (result.kind === "picture") {
          result.image.release();
        }
        fail("changed");
        return;
      }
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
        take(page, sharpness, result);
      }
    }
  };

  const run = async () => {
    const file = await source.open(signal);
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
          // One asked at a sharpness that is no longer wanted is given up too.
          : wanted(count).includes(current.page) && Math.abs(sharpnessFor(current.page) / current.sharpness - 1) <= SAME_SHARPNESS;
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
