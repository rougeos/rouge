// The thumbnails of a PDF's pages in a Quick Look panel (quickLook.tsx), beside the pages on the
// panel's own background, as a window's sidebar is beside its content (the owner, 2026-12-28:
// "outside of the rounded panel (as if it was a sidebar)"). A press shows a page, and the page in
// view is marked and kept in sight. As with the pages, each is as wide as the others and as high as
// its own shape, and only those near the view are mounted.
import { t, Tr } from "@rouge-kit/intl";
import { Image, native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useLayoutEffect, useRef, type FC } from "react";
import { Column } from "./column.tsx";
import { Pressable } from "./pressable.tsx";
import { keptPlace, LARGEST_THUMBNAIL, pageAt, THUMBNAILS_WIDTH, thumbnailSize, type QuickLookLook } from "./quickLookSize.ts";
import type { QuickLookPageRange, QuickLookPagesController } from "./useQuickLookPages.ts";

//
// Constants.
//

/** Around a thumbnail, where the mark of the page in view is drawn (`Edge`). */
const EDGE = 3;

/** The number under it (`PageNumber`), and the gap to the next one. */
const NUMBER_HEIGHT = 18;
const GAP = 8;

/** Mounted before and after those in view, so that a quick scroll meets sheets and no gap. */
const MOUNTED_AROUND = 6;

const FIRST: QuickLookPageRange = { first: 1, last: 1 };

//
// Props.
//

interface QuickLookThumbnailsProps {
  readonly look: QuickLookLook;
  readonly pages: QuickLookPagesController;
  /** The page in view. */
  readonly page: number;
  /** The thumbnails in view, as `onLook` said it last. */
  readonly inView: QuickLookPageRange | undefined;
  /** How much of them is seen at once. */
  readonly height: number;
  readonly testID: string | undefined;
  readonly onLook: (inView: QuickLookPageRange) => void;
  readonly onChoose: (page: number) => void;
}

//
// Style.
//

const Scroller = tiwi.scroll`
  shrink-0

  ${{
    look: {
      // The panel is as white as the paper there.
      flush: "bg-surface-3",
      inset: "",
    },
  }}
`;

const All = tiwi.view`
  relative
  w-full
  shrink-0
`;

// Where it is comes with `style`: the distance from the start and from the top.
const Place = tiwi(Pressable)`
  absolute
  w-full
  flex
  flex-col
  items-center
`;

const Edge = tiwi(Column)`
  p-[3px]
  rounded-md
  corner-continuous

  ${{
    current: "bg-accent",
  }}
`;

const Picture = tiwi(Image)`
  rounded-[3px]
  corner-continuous
`;

// One not read yet, or that cannot be: paper, in dark as well, as the page will be.
const Sheet = tiwi.view`
  rounded-[3px]
  corner-continuous
  bg-white
`;

const PageNumber = tiwi.text`
  h-[18px]
  text-xs

  ${{
    current: {
      yes: "text-primary",
      no: "text-secondary",
    },
  }}
`;

//
// Component.
//

export const QuickLookThumbnails: FC<QuickLookThumbnailsProps> = props => {
  const { look: panelLook, pages, page: current, inView, height, testID, onLook, onChoose } = props;
  const count = pages.count ?? 0;
  const shape = pages.shape ?? { width: 1, height: 1 };
  const { width } = thumbnailSize(shape);
  // As wide as the first one's and as high as its own shape, but for one too tall for that.
  const sizeOf = (page: number) => {
    const own = pages.shapes.get(page) ?? shape;
    const height = Math.max(1, Math.round(width * own.height / own.width));
    return height <= LARGEST_THUMBNAIL.height ? { w: width, h: height } : { w: Math.max(1, Math.round(LARGEST_THUMBNAIL.height * own.width / own.height)), h: LARGEST_THUMBNAIL.height };
  };
  const tops = [0];
  for (let page = 1; page <= count; page++) {
    tops.push(tops[page - 1]! + sizeOf(page).h + 2 * EDGE + NUMBER_HEIGHT + GAP);
  }
  const scrollerRef = useRef<HostNode>(null);
  const at = useRef({ y: 0, tops, current: 0, height });

  const look = (y: number) => {
    at.current = { ...at.current, y, tops };
    const next = { first: pageAt(tops, y), last: pageAt(tops, y + height) };
    if (next.first !== inView?.first || next.last !== inView.last) {
      onLook(next);
    }
  };

  // The page in view is kept in sight, unless the person has scrolled its thumbnail away.
  useLayoutEffect(() => {
    const was = at.current;
    const wasInSight = was.current > 0 && was.tops[was.current - 1]! >= was.y - 0.5 && was.tops[was.current]! - GAP <= was.y + was.height + 0.5;
    let y = keptPlace(was.tops, tops, was.y);
    if (current !== was.current || height !== was.height || wasInSight) {
      const start = tops[current - 1]!;
      y = start < y ? start : Math.max(y, tops[current]! - GAP - height);
    }
    y = Math.max(0, Math.min(y, tops[count]! - GAP - height));
    if (Math.abs(y - was.y) >= 0.5 && scrollerRef.current) {
      native.show(scrollerRef.current, { offset: y });
    }
    at.current = { ...at.current, current, height };
    look(y);
  }, [current, height, tops.join()]);

  const { first, last } = inView ?? FIRST;
  const mounted: number[] = [];
  for (let page = Math.max(1, first - MOUNTED_AROUND); page <= Math.min(count, last + MOUNTED_AROUND); page++) {
    mounted.push(page);
  }
  return (
    <Scroller ref={scrollerRef} $look={panelLook} role="group" aria-label={t`Thumbnails`} initialScroll="start" style={{ w: THUMBNAILS_WIDTH }} testID={testID && `${testID}-thumbnails`} onScroll={({ y }) => look(y)}>
      <All role="none" style={{ h: tops[count]! - GAP }}>
        {mounted.map(page => {
          const pixels = pages.thumbnails.get(page);
          const box = sizeOf(page);
          return (
            <Place key={page} label={t`Page ${page}`} isSelected={page === current} isFocusable={false} style={{ abs: [0, tops[page - 1]!] }} testID={testID && `${testID}-thumbnail-${page}`} onPress={() => onChoose(page)}>
              <Edge $current={page === current} role="none">
                {pixels ? <Picture source={{ pixels }} fit="contain" isDecorative style={box} /> : <Sheet role="none" style={box} />}
              </Edge>
              <PageNumber $current={page === current ? "yes" : "no"}><Tr>{page}</Tr></PageNumber>
            </Place>
          );
        })}
      </All>
    </Scroller>
  );
};
