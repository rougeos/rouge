// The thumbnails of a document's pages, one under the other: a sidebar beside the pages (T102, T2816;
// the owner, 2026-12-28: "outside of the rounded panel (as if it was a sidebar)", and 2026-12-30, of
// Preview: "offer an optional sidebar to view page thumbails"). A press chooses a page, and the page
// given is marked and kept in sight. Each is as wide as the first and as high as its own shape, and
// only those near the view are mounted.
//
// When another document takes this one's place, the strip begins with the marked page in sight:
// nothing of the place in the one before is kept. It knows another by its number of pages, which goes
// through 0 while it is read. A caller that swaps documents without that gives the strip the
// document's `key`.
//
// With `isFocusable` the strip is one stop for Tab, and Up, Down, Home and End choose a page.
import { t, Tr, type Text } from "@rouge-kit/intl";
import { Image, native, useViewSize, type HostNode, type ImageSource } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { Column } from "./column.tsx";
import { keptPlace, LARGEST_THUMBNAIL, pageAt, PAGE_GAP, pageLayout, THUMBNAILS_WIDTH, type PageRange, type PageShape } from "./pageLayout.ts";
import { Pressable } from "./pressable.tsx";

//
// Constants.
//

/** Around a thumbnail, where the mark of the page in view is drawn (`Edge`). */
const EDGE = 3;

/** The number under it (`PageNumber`). */
const NUMBER_HEIGHT = 18;

/** Mounted before and after those in view, so that a quick scroll meets sheets and no gap. */
const MOUNTED_AROUND = 6;

//
// Props.
//

export interface PageThumbnailsProps {
  /** The pages of the document. */
  readonly count: number;
  /** By number, the shape of each page that is known; the first one's stands for the others. */
  readonly shapes: ReadonlyMap<number, PageShape>;
  /** By number, the pictures there are: a page without one is blank paper. */
  readonly thumbnails: ReadonlyMap<number, ImageSource>;
  /** The page to mark: the one in view. */
  readonly page: number;
  /** Its accessible name. */
  readonly label: Text;
  /** Reached by Tab, and the arrows choose a page. Not, where what lies beside keeps the keys. */
  readonly isFocusable?: boolean;
  /** How much of it is seen at once, where the caller knows: else it is measured. */
  readonly height?: number;
  /** An adjustment such as a background. */
  readonly className?: string;
  readonly testID?: string;
  readonly onChoose: (page: number) => void;
  /** The thumbnails in view, when they change: what to read. */
  readonly onLook?: (inView: PageRange) => void;
}

//
// Style.
//

const List = tiwi.scroll`
  shrink-0
  min-h-0
  focus-visible:ring-2
  ring-focus-ring
  ring-inset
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

export const PageThumbnails: FC<PageThumbnailsProps> = props => {
  const { count, shapes, thumbnails, page: current, label, isFocusable, height: given, className, testID, onChoose, onLook } = props;
  const scrollerRef = useRef<HostNode>(null);
  const measured = useViewSize(scrollerRef);
  const height = given ?? measured?.height ?? 0;
  const [inView, setInView] = useState<PageRange>({ first: 1, last: 1 });
  // As wide as the first one's and as high as its own shape, but for one too tall for that.
  const first = shapes.get(1) ?? { width: 1, height: 1 };
  const width = Math.max(1, Math.round(first.width * Math.min(LARGEST_THUMBNAIL.width / first.width, LARGEST_THUMBNAIL.height / first.height)));
  const { tops, heights } = pageLayout({ count, shapes, width, gap: PAGE_GAP, maxHeight: LARGEST_THUMBNAIL.height, below: 2 * EDGE + NUMBER_HEIGHT });
  // The page to keep in sight: the one given may still be of a longer document.
  const marked = Math.max(1, Math.min(count, current));
  const at = useRef({ y: 0, tops, count, current: 0, height });
  const told = useRef<PageRange>(undefined);

  const look = (y: number) => {
    if (count === 0) {
      return;
    }
    at.current = { ...at.current, y, tops, count };
    const next = { first: pageAt(tops, y), last: pageAt(tops, y + height) };
    if (next.first !== told.current?.first || next.last !== told.current.last) {
      told.current = next;
      setInView(next);
      onLook?.(next);
    }
  };

  // The page given is kept in sight, unless the person has scrolled its thumbnail away.
  useLayoutEffect(() => {
    if (count === 0) {
      at.current = { y: 0, tops, count, current: 0, height };
      told.current = undefined;
      return;
    }
    if (height === 0) {
      return;
    }
    const was = at.current;
    const isAnother = count !== was.count;
    const wasInSight = was.current > 0 && was.tops[was.current - 1]! >= was.y - 0.5 && was.tops[was.current]! - PAGE_GAP <= was.y + was.height + 0.5;
    let y = isAnother ? 0 : keptPlace(was.tops, tops, was.y);
    if (isAnother || marked !== was.current || height !== was.height || wasInSight) {
      const start = tops[marked - 1]!;
      y = start < y ? start : Math.max(y, tops[marked]! - PAGE_GAP - height);
    }
    y = Math.max(0, Math.min(y, tops[count]! - PAGE_GAP - height));
    if ((isAnother || Math.abs(y - was.y) >= 0.5) && scrollerRef.current) {
      native.show(scrollerRef.current, { offset: y });
    }
    at.current = { ...at.current, count, current: marked, height };
    look(y);
  }, [current, height, tops.join()]);

  const mounted: number[] = [];
  for (let page = Math.max(1, inView.first - MOUNTED_AROUND); page <= Math.min(count, inView.last + MOUNTED_AROUND); page++) {
    mounted.push(page);
  }
  const choose = (page: number) => onChoose(Math.min(count, Math.max(1, page)));
  return (
    <List
      ref={scrollerRef}
      className={className}
      role="group"
      aria-label={label}
      aria-description={isFocusable ? t`Page ${current} of ${count}` : undefined}
      focusable={isFocusable}
      keys={isFocusable ? ["ArrowUp", "ArrowDown", "Home", "End"] : undefined}
      onKeyDown={isFocusable ? e => choose(e.key === "ArrowUp" ? current - 1 : e.key === "ArrowDown" ? current + 1 : e.key === "Home" ? 1 : count) : undefined}
      initialScroll="start"
      style={{ w: THUMBNAILS_WIDTH }}
      testID={testID && `${testID}-thumbnails`}
      onScroll={({ y }) => look(y)}
    >
      <All role="none" style={{ h: Math.max(0, tops[count]! - PAGE_GAP) }}>
        {mounted.map(page => {
          const source = thumbnails.get(page);
          const shape = shapes.get(page) ?? first;
          const tall = heights[page - 1]!;
          // One cut to the largest height is as narrow as its shape makes it there.
          const box = { w: Math.min(width, Math.max(1, Math.round(tall * shape.width / shape.height))), h: tall };
          return (
            <Place key={page} label={t`Page ${page}`} isSelected={page === current} isFocusable={false} style={{ abs: [0, tops[page - 1]!] }} testID={testID && `${testID}-thumbnail-${page}`} onPress={() => onChoose(page)}>
              <Edge $current={page === current} role="none">
                {source ? <Picture source={source} fit="contain" isDecorative style={box} /> : <Sheet role="none" style={box} />}
              </Edge>
              <PageNumber $current={page === current ? "yes" : "no"}><Tr>{page}</Tr></PageNumber>
            </Place>
          );
        })}
      </All>
    </List>
  );
};
