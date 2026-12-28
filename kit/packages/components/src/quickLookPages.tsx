// The pages of a PDF in a Quick Look panel (quickLook.tsx), one under the other, each as wide as the
// panel and as high as its own shape (the owner, 2026-12-28: no letterboxing). The size of a page is
// known only once it is read, and the first one's stands for it until then; the page in view stays
// where it is when one above it turns out to be of another height. Only the pages near the view are
// mounted: the content's height stands for the others.
import { NextPage, PreviousPage, useCommandHandler } from "@rouge-kit/commands";
import { t, Tr } from "@rouge-kit/intl";
import { Image, native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useEffect, useLayoutEffect, useRef, useState, type FC, type RefObject } from "react";
import { Column } from "./column.tsx";
import { keptPlace, PAGE_GAP, pageAt } from "./quickLookSize.ts";
import type { QuickLookPageFailure, QuickLookPageRange, QuickLookPagesController } from "./useQuickLookPages.ts";

//
// Types.
//

/** What is in view. */
export interface QuickLookPagesView extends QuickLookPageRange {
  /** The page the title bar names: the one most in view. */
  readonly page: number;
}

//
// Constants.
//

export const FIRST_VIEW: QuickLookPagesView = { first: 1, last: 1, page: 1 };

/** Pages mounted before and after those in view, so that a quick scroll meets sheets and no gap. */
const MOUNTED_AROUND = 3;

/** How long a page in view is waited for before it says that it is loading. */
const SLOW_MS = 500;

//
// Functions.
//

/** What is in view of pages that start at `tops` (`QuickLookPagesSizes`), at `y` points from the
 *  column's start in a view `height` tall. The one named is that of which the largest part is seen: of
 *  pages seen as much the first, but at the column's end the last, so that each one can be. */
export function pagesInView(y: number, height: number, tops: readonly number[]): QuickLookPagesView {
  const count = tops.length - 1;
  const [first, last] = [pageAt(tops, y), pageAt(tops, y + height)];
  const own = (page: number) => tops[page]! - tops[page - 1]! - PAGE_GAP;
  const seen = (page: number) => Math.min(y + height, tops[page]! - PAGE_GAP) - Math.max(y, tops[page - 1]!);
  let page = first;
  for (let each = first + 1; each <= last; each++) {
    // By a point at least, which a place between two points does not make.
    if (seen(each) / own(each) >= (seen(page) + 1) / own(page)) {
      page = each;
    }
  }
  const isAtEnd = y > 0 && y + height >= tops[count]! - PAGE_GAP - 1;
  return { first, last, page: isAtEnd ? count : page };
}

//
// Props.
//

interface QuickLookPagesProps {
  readonly name: string;
  readonly pages: QuickLookPagesController;
  /** Of every page, where each starts, and how much of the column is seen at once
   *  (`QuickLookPagesSizes`). */
  readonly width: number;
  readonly tops: readonly number[];
  readonly height: number;
  readonly inView: QuickLookPagesView;
  /** The column: a page chosen elsewhere scrolls it. */
  readonly columnRef: RefObject<HostNode | null>;
  readonly testID: string | undefined;
  readonly onLook: (inView: QuickLookPagesView) => void;
}

//
// Style.
//

const Scroller = tiwi.scroll`
  w-full
  flex-1
  min-h-0
  bg-surface-3
`;

const All = tiwi.view`
  relative
  w-full
  shrink-0
`;

// Where it is comes with `style`: the distance from the start and from the top.
const Place = tiwi.view`
  absolute
  w-full
  flex
  flex-row
  justify-center
`;

// A page not read yet, and one that cannot be: paper, in dark as well, as the page will be.
const Sheet = tiwi(Column)`
  items-center
  justify-center
  bg-white
`;

const Picture = tiwi(Image)`
  shrink-0
`;

const Reason = tiwi.text`
  text-sm
  text-black/55
`;

//
// Component.
//

export const QuickLookPages: FC<QuickLookPagesProps> = props => {
  const { name, pages, width, tops, height, inView, columnRef, testID, onLook } = props;
  const count = tops.length - 1;
  const [slowPage, setSlowPage] = useState<number>();
  const at = useRef({ y: 0, tops });
  const waitedFor = pages.pages.has(inView.page) ? undefined : inView.page;

  useEffect(() => {
    if (waitedFor === undefined) return undefined;
    const timer = setTimeout(() => setSlowPage(waitedFor), SLOW_MS);
    return () => clearTimeout(timer);
  }, [waitedFor]);

  const look = (y: number) => {
    at.current = { y, tops };
    const next = pagesInView(y, height, tops);
    if (next.first !== inView.first || next.last !== inView.last || next.page !== inView.page) {
      onLook(next);
    }
  };
  // What the view holds follows from the sizes too: the first time, when a page is read, and when the
  // pages are drawn at another size, for the window's or for the thumbnails beside them. The place in
  // the page is kept.
  useLayoutEffect(() => {
    const was = at.current;
    const y = Math.max(0, Math.min(keptPlace(was.tops, tops, was.y), tops[count]! - PAGE_GAP - height));
    if (Math.abs(y - was.y) >= 0.5 && columnRef.current) {
      native.show(columnRef.current, { offset: y });
    }
    look(y);
  }, [height, tops]);

  const turnTo = (page: number) => {
    if (columnRef.current) {
      native.scrollTo(columnRef.current, 0, tops[Math.min(count, Math.max(1, page)) - 1]!);
    }
  };
  // To the start of a page: of this one first, going back from the middle of it.
  useCommandHandler(PreviousPage, () => turnTo(pageAt(tops, at.current.y - 1)));
  useCommandHandler(NextPage, () => turnTo(pageAt(tops, at.current.y + 1) + 1));

  const mounted: number[] = [];
  for (let page = Math.max(1, inView.first - MOUNTED_AROUND); page <= Math.min(count, inView.last + MOUNTED_AROUND); page++) {
    mounted.push(page);
  }
  return (
    // The start is asked for: the core keeps a scroll area's place by its `testID`, so without it the
    // next PDF would show from where this one was left.
    <Scroller ref={columnRef} role="group" aria-label={t`Pages`} initialScroll="start" testID={testID && `${testID}-pages`} onScroll={({ y }) => look(y)}>
      <All role="none" style={{ h: tops[count]! - PAGE_GAP }}>
        {mounted.map(page => {
          const read = pages.pages.get(page);
          const label = t.string`${name}, page ${page} of ${count}`;
          const box = { w: width, h: tops[page]! - tops[page - 1]! - PAGE_GAP };
          return (
            <Place key={page} role="none" style={{ abs: [0, tops[page - 1]!] }}>
              {read?.kind === "picture" ? (
                <Picture source={{ pixels: read.pixels }} fit="contain" label={label} style={box} testID={testID && `${testID}-page-${page}`} />
              ) : (
                <Sheet role="group" aria-label={label} style={box} testID={testID && `${testID}-page-${page}`}>
                  {read ? <Reason>{pageReason(read.failure)}</Reason> : page === slowPage ? <Reason><Tr>Loading…</Tr></Reason> : undefined}
                </Sheet>
              )}
            </Place>
          );
        })}
      </All>
    </Scroller>
  );
};

const pageReason = (failure: QuickLookPageFailure) =>
  failure === "corrupt" ? t`This page is damaged.` : failure === "tooLarge" ? t`This page is too large to preview.` : t`This page can’t be shown.`;
