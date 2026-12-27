// The pages of a PDF in a Quick Look panel (quickLook.tsx), one under the other. Every page has a
// place of the first one's shape, since the size of a page is known only once it is read: a page of
// another shape is fitted in it, and nothing moves as pages come. Only the pages near the view are
// mounted: the content's height stands for the others, so the scroll bar is right from the start.
import { t, Tr } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useEffect, useState, type FC } from "react";
import { Column } from "./column.tsx";
import { PAGE_GAP, type Size } from "./quickLookSize.ts";
import type { QuickLookPageFailure, QuickLookPageRange, QuickLookPagesController } from "./useQuickLookPages.ts";

//
// Types.
//

/** What is in view. */
export interface QuickLookPagesView extends QuickLookPageRange {
  /** The page that the middle of the view is on: the one the title bar names. */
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

/** What is in view of `count` pages, each in `place` points of the column with the gap after it, at
 *  `y` points from the start in a view `height` tall. */
export function pagesInView(y: number, height: number, place: number, count: number): QuickLookPagesView {
  const at = (point: number) => Math.min(count, Math.max(1, Math.floor((point - PAGE_GAP) / place) + 1));
  return { first: at(y), last: at(y + height), page: at(y + height / 2) };
}

//
// Props.
//

interface QuickLookPagesProps {
  readonly name: string;
  readonly pages: QuickLookPagesController;
  /** The place of each page, and how much of the column is seen at once. */
  readonly size: Size;
  readonly height: number;
  readonly inView: QuickLookPagesView;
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
  const { name, pages, size, height, inView, testID, onLook } = props;
  const count = pages.count ?? 0;
  const place = size.height + PAGE_GAP;
  const box = { w: size.width, h: size.height };
  const [slowPage, setSlowPage] = useState<number>();
  const waitedFor = pages.pages.has(inView.page) ? undefined : inView.page;

  useEffect(() => {
    if (waitedFor === undefined) return undefined;
    const timer = setTimeout(() => setSlowPage(waitedFor), SLOW_MS);
    return () => clearTimeout(timer);
  }, [waitedFor]);

  // What the view holds follows from the sizes too: the first time, and when the window changes.
  const look = (y: number) => {
    const next = pagesInView(y, height, place, count);
    if (next.first !== inView.first || next.last !== inView.last || next.page !== inView.page) {
      onLook(next);
    }
  };
  useEffect(() => look((inView.first - 1) * place), [height, place, count]);

  const mounted: number[] = [];
  for (let page = Math.max(1, inView.first - MOUNTED_AROUND); page <= Math.min(count, inView.last + MOUNTED_AROUND); page++) {
    mounted.push(page);
  }
  return (
    // The start is asked for: the core keeps a scroll area's place by its `testID`, so without it the
    // next PDF would show from where this one was left.
    <Scroller role="group" aria-label={t`Pages`} initialScroll="start" testID={testID && `${testID}-pages`} onScroll={({ y }) => look(y)}>
      <All role="none" style={{ h: count * place + PAGE_GAP }}>
        {mounted.map(page => {
          const read = pages.pages.get(page);
          const label = t.string`${name}, page ${page} of ${count}`;
          return (
            <Place key={page} role="none" style={{ abs: [0, PAGE_GAP + (page - 1) * place] }}>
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
