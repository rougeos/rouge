// Where the pages of a document go when they are laid one under the other, each as wide as the others
// and as high as its own shape (T102, T2816): the arithmetic of a reading column and of its thumbnails
// (pageThumbnails.tsx). A page's shape is known only once it is read, and the first one's stands for
// it until then; `kept` and a zoom view's `parts` hold what is in view while they arrive.
//
// Lengths are in whatever `width` is in: points of the view for a scroll area, the content's points
// for a zoom view. Pages are counted from 1.

//
// Types.
//

/** A page's own size, or anything of its shape. */
export interface PageShape {
  readonly width: number;
  readonly height: number;
}

/** Page numbers, both ends included. */
export interface PageRange {
  readonly first: number;
  readonly last: number;
}

/** What is in view. */
export interface PagesInView extends PageRange {
  /** The page to name and to mark: the one most in view. */
  readonly page: number;
}

export interface PageLayout {
  /** Where each page starts, and after the last where a next one would: a zoom view's `parts`, and
   *  where to move to for a page (`tops[page - 1]`). */
  readonly tops: readonly number[];
  /** Each page's own height. */
  readonly heights: readonly number[];
  /** The column as a whole. */
  readonly size: PageShape;
  /** The page at `y` from the column's start. */
  readonly pageAt: (y: number) => number;
  /** What is in view from `y`, `height` high. */
  readonly inView: (y: number, height: number) => PagesInView;
  /** The page that Page Up (`by` -1) or Page Down (1) goes to from `y` (`turnedPage`). */
  readonly turned: (y: number, by: -1 | 1) => number;
  /** Where a view that was at `y` of this column laid out as `was` is now: at the same place in the
   *  same page. For a scroll area; a zoom view does this itself (`parts`). */
  readonly kept: (was: PageLayout, y: number) => number;
}

export interface PageLayoutOptions {
  /** The pages of the document. */
  readonly count: number;
  /** By number, the shape of each page that was read. */
  readonly shapes: ReadonlyMap<number, PageShape>;
  /** Of every page. */
  readonly width: number;
  /** Between two pages. */
  readonly gap: number;
  /** No page is higher than this: a taller one is to be drawn narrower, at its shape. */
  readonly maxHeight?: number;
  /** Taken under each page for what is drawn with it, such as its number. */
  readonly below?: number;
}

//
// Constants.
//

/** Between two pages of a PDF in Quick Look, and between two thumbnails. */
export const PAGE_GAP = 8;

/** The width of a strip of thumbnails (`PageThumbnails`), and the largest one is drawn: also what to
 *  decode it for. */
export const THUMBNAILS_WIDTH = 104;
export const LARGEST_THUMBNAIL: PageShape = { width: 72, height: 96 };

//
// Functions.
//

/** The page at `y` points from the start of a column whose pages start at `tops`. */
export function pageAt(tops: readonly number[], y: number): number {
  return Math.max(1, Math.min(tops.length - 1, tops.findLastIndex(top => top <= y) + 1));
}

/** The page that Page Up (`by` -1) or Page Down (1) goes to from `y`: to the start of a page, and
 *  going back from the middle of one, of that one first. */
export function turnedPage(tops: readonly number[], y: number, by: -1 | 1): number {
  return by < 0 ? pageAt(tops, y - 1) : Math.min(tops.length - 1, pageAt(tops, y + 1) + 1);
}

/** Where a view at `y` of a column laid out as `was` is once the column is laid out as `tops`: at the
 *  same place in the same page, so that nothing moves when a page above it gets its own shape. */
export function keptPlace(was: readonly number[], tops: readonly number[], y: number): number {
  // The pages that are in both.
  const count = Math.min(was.length, tops.length) - 1;
  if (count < 1) {
    return 0;
  }
  // A place in a page that is gone is the column's end.
  if (tops.length < was.length && y >= was[count]!) {
    return tops[count]!;
  }
  const page = Math.min(count, pageAt(was, y));
  const into = (y - was[page - 1]!) / (was[page]! - was[page - 1]!);
  return tops[page - 1]! + into * (tops[page]! - tops[page - 1]!);
}

/** What is in view of pages that start at `tops`, `gap` between them, at `y` points from the column's
 *  start in a view `height` tall. The one named is that of which the largest part is seen: of pages
 *  seen as much the first, but at the column's end the last, so that each one can be. */
export function pagesInView(y: number, height: number, tops: readonly number[], gap = PAGE_GAP): PagesInView {
  const count = tops.length - 1;
  const [first, last] = [pageAt(tops, y), pageAt(tops, y + height)];
  const own = (page: number) => tops[page]! - tops[page - 1]! - gap;
  const seen = (page: number) => Math.min(y + height, tops[page]! - gap) - Math.max(y, tops[page - 1]!);
  let page = first;
  for (let each = first + 1; each <= last; each++) {
    // By a point at least, which a place between two points does not make.
    if (seen(each) / own(each) >= (seen(page) + 1) / own(page)) {
      page = each;
    }
  }
  const isAtEnd = y > 0 && y + height >= tops[count]! - gap - 1;
  return { first, last, page: isAtEnd ? count : page };
}

export function pageLayout(options: PageLayoutOptions): PageLayout {
  const { count, shapes, width, gap, maxHeight = Infinity, below = 0 } = options;
  const first = shapes.get(1) ?? { width: 1, height: 1 };
  const tops = [0];
  const heights: number[] = [];
  for (let page = 1; page <= count; page++) {
    const shape = shapes.get(page) ?? first;
    heights.push(Math.min(maxHeight, Math.max(1, Math.round(width * shape.height / shape.width))));
    tops.push(tops[page - 1]! + heights[page - 1]! + below + gap);
  }
  return {
    tops,
    heights,
    size: { width, height: Math.max(0, tops[count]! - gap) },
    pageAt: y => pageAt(tops, y),
    inView: (y, height) => pagesInView(y, height, tops, gap),
    turned: (y, by) => turnedPage(tops, y, by),
    kept: (was, y) => keptPlace(was.tops, tops, y),
  };
}
