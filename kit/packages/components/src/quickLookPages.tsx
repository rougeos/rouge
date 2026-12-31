// The pages of a PDF in a Quick Look panel (quickLook.tsx): a scroll area of the library's column of
// pages (pageColumn.tsx), each as wide as the panel and as high as its own shape (the owner,
// 2026-12-28: no letterboxing). The size of a page is known only once it is read, and the first one's
// stands for it until then; the page in view stays where it is when one above it turns out to be of
// another height.
import { NextPage, PreviousPage, useCommandHandler } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useImperativeHandle, useLayoutEffect, useRef, type FC, type RefObject } from "react";
import { PageColumn } from "./pageColumn.tsx";
import { keptPlace, PAGE_GAP, pagesInView, turnedPage, type PagesInView } from "./pageLayout.ts";
import type { DocumentPagesController } from "./useDocumentPages.ts";

//
// Constants.
//

export const FIRST_VIEW: PagesInView = { first: 1, last: 1, page: 1 };

//
// Props.
//

interface QuickLookPagesProps {
  readonly name: string;
  readonly pages: DocumentPagesController;
  /** Of every page, where each starts, and how much of the column is seen at once
   *  (`QuickLookPagesSizes`). */
  readonly width: number;
  readonly tops: readonly number[];
  readonly height: number;
  readonly inView: PagesInView;
  /** Given the way to a page, for one chosen elsewhere. */
  readonly turnRef: RefObject<((page: number) => void) | null>;
  readonly testID: string | undefined;
  readonly onLook: (inView: PagesInView) => void;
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

//
// Component.
//

export const QuickLookPages: FC<QuickLookPagesProps> = props => {
  const { name, pages, width, tops, height, inView, turnRef, testID, onLook } = props;
  const count = tops.length - 1;
  const at = useRef({ y: 0, tops });
  const scrollerRef = useRef<HostNode>(null);
  const held = (y: number) => Math.max(0, Math.min(y, tops[count]! - PAGE_GAP - height));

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
    const y = held(keptPlace(was.tops, tops, was.y));
    if (Math.abs(y - was.y) >= 0.5 && scrollerRef.current) {
      native.show(scrollerRef.current, { offset: y });
    }
    look(y);
  }, [height, tops]);

  // The place asked for is kept at once: a page key can come before the scroll is told, and counts
  // from there.
  const turnTo = (page: number) => {
    if (scrollerRef.current) {
      const y = held(tops[Math.min(count, Math.max(1, page)) - 1]!);
      at.current = { y, tops };
      native.scrollTo(scrollerRef.current, 0, y);
    }
  };
  useImperativeHandle(turnRef, () => turnTo);
  useCommandHandler(PreviousPage, () => turnTo(turnedPage(tops, at.current.y, -1)));
  useCommandHandler(NextPage, () => turnTo(turnedPage(tops, at.current.y, 1)));

  return (
    // The start is asked for: the core keeps a scroll area's place by its `testID`, so without it the
    // next PDF would show from where this one was left.
    <Scroller ref={scrollerRef} role="group" aria-label={t`Pages`} initialScroll="start" testID={testID && `${testID}-pages`} onScroll={({ y }) => look(y)}>
      <PageColumn name={name} pages={pages.pages} tops={tops} width={width} inView={inView} testID={testID} />
    </Scroller>
  );
};
