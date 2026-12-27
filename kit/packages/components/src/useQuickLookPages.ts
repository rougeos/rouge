// The pages of the PDF a Quick Look panel shows (T102, T1062): the first page first, then the pages
// near what is in view, one at a time, each decoded by the base system's confined helper
// (`readPicture`). As with a picture (useQuickLookPicture.ts), a showing is one life of the hook: the
// panel keys the part that calls it by the item's id.
//
// The file is opened once and stays open for the showing, so every page is of one file. An open file
// keeps its drive from being ejected: a caller that ejects one removes the panel first.
import type { OpenFile } from "@rouge-kit/fs";
import { readPicture, type PictureResult } from "@rouge-kit/pictures";
import { controller, useDisplayScale, type DecodedImage, type ImageErrorKind } from "@rouge-kit/react";
import { useEffect, useRef, useState } from "react";
import type { QuickLookItem } from "./quickLook.tsx";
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
  /** By number. Only the pages near what is in view are kept. */
  readonly pages: ReadonlyMap<number, QuickLookPage>;
  /** Why nothing of the file is shown. */
  readonly failure: QuickLookPageFailure | undefined;
}

/** The pages of one open file, being read until `end`. */
export interface QuickLookPagesReading {
  /** What is in view now. A page being read that is no longer near it is given up. */
  readonly look: (inView: QuickLookPageRange) => void;
  readonly end: () => void;
}

//
// Constants.
//

const WAITING: QuickLookPagesController = { count: undefined, shape: undefined, pages: new Map(), failure: undefined };

/** The largest a page is drawn, in points: also what it is decoded for. */
const LARGEST_PAGE = { width: 520, height: 1040 };

/** The most memory the pages of a showing take, the one being read included. The app may hold
 *  256 MiB of pictures in all (`decodedImage`). */
export const PAGES_LIMIT = 48 * 1024 * 1024;

const BYTES_PER_PIXEL = 4;

/** The sharpest a page is decoded, in pixels to a point: a third of the limit for the largest page,
 *  so that there is always room for the one in view and one on each side. */
const SHARPEST = Math.sqrt(PAGES_LIMIT / 3 / (LARGEST_PAGE.width * LARGEST_PAGE.height * BYTES_PER_PIXEL));

//
// Controller.
//

export const useQuickLookPages = controller(function useQuickLookPages(item: QuickLookItem, inView: QuickLookPageRange): QuickLookPagesController {
  return usePagesReadBy(item, inView, readPicture);
});

/** The controller with another reader in place of the system's: for the tests, and for a canvas,
 *  which have no picture helper. */
export function usePagesReadBy(item: QuickLookItem, inView: QuickLookPageRange, read: typeof readPicture): QuickLookPagesController {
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
  useEffect(() => reading.current?.look({ first: inView.first, last: inView.last }), [item.id, inView.first, inView.last]);

  return state;
}

/** Opens the file and reads its pages until `end`, which closes it and lets every page go. `onChange`
 *  is told each time there is something else to show, and nothing after `end`. */
export function readPages(item: QuickLookItem, read: typeof readPicture, scale: () => number, onChange: (state: QuickLookPagesController) => void): QuickLookPagesReading {
  const showing = new AbortController();
  const { signal } = showing;
  const pages = new Map<number, QuickLookPage>();
  let { count, shape, failure } = WAITING;
  let view: QuickLookPageRange = { first: 1, last: 1 };
  let current: { readonly page: number; readonly cancel: AbortController } | undefined;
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

  const tell = () => {
    if (!signal.aborted) {
      onChange({ count, shape, failure, pages: new Map(pages) });
    }
  };

  /** Told before they are let go, so that nothing is drawn with a page that has gone. */
  const drop = (gone: readonly number[]) => {
    const pictures = gone.map(page => pages.get(page));
    gone.forEach(page => pages.delete(page));
    tell();
    pictures.forEach(page => page?.kind === "picture" && page.pixels.release());
  };

  const fail = (why: QuickLookPageFailure) => {
    failure = why;
    drop([...pages.keys()]);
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

  const box = () => {
    const sharpness = Math.min(scale(), SHARPEST);
    return { width: Math.floor(LARGEST_PAGE.width * sharpness), height: Math.floor(LARGEST_PAGE.height * sharpness) };
  };

  const next = (size: PictureSize) => {
    if (count === undefined) {
      return 1;
    }
    const page = wanted(count).find(each => !pages.has(each));
    return page !== undefined && makeRoom(page, size.width * size.height * BYTES_PER_PIXEL) ? page : undefined;
  };

  const take = (page: number, result: PictureResult) => {
    if (result.kind === "canceled") {
      return;
    }
    if (result.kind === "picture" && result.page === page) {
      count = result.pages;
      shape ??= result.original;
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
      const size = box();
      const page = next(size);
      if (page === undefined) {
        await new Promise<void>(resolve => { wake = resolve; });
        continue;
      }
      const cancel = new AbortController();
      current = { page, cancel };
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
        drop([...pages.keys()]);
        continue;
      }
      if (result.kind !== "canceled") {
        hasChanged = false;
      }
      take(page, result);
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
    look: inView => {
      view = inView;
      if (current && count !== undefined && !wanted(count).includes(current.page)) {
        current.cancel.abort();
      }
      wake();
    },
    end: () => {
      showing.abort();
      current?.cancel.abort();
      wake();
      drop([...pages.keys()]);
    },
  };
}
