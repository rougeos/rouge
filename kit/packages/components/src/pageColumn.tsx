// The pages of a document as its reader shows them, one under the other at their places
// (pageLayout.ts): each page's picture, or paper in its place while it is read or where it cannot be
// (T102, T2816). What moves them is around it: a scroll area in Quick Look, a zoom view in an app's
// reader. Only the pages near the view are mounted: the column's height stands for the others.
import { t, Tr } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useEffect, useState, type FC } from "react";
import { Column } from "./column.tsx";
import { PAGE_GAP, type PagesInView } from "./pageLayout.ts";
import type { DocumentPage, DocumentPageFailure } from "./useDocumentPages.ts";

//
// Constants.
//

/** Pages mounted before and after those in view, so that a quick scroll meets sheets and no gap. */
const MOUNTED_AROUND = 3;

/** How long a page in view is waited for before it says that it is loading. */
const SLOW_MS = 500;

//
// Props.
//

export interface PageColumnProps {
  /** The document's name, for each page's. */
  readonly name: string;
  /** By number, the pages there are (`useDocumentPages`). */
  readonly pages: ReadonlyMap<number, DocumentPage>;
  /** Where each page starts, `PAGE_GAP` between them (`pageLayout`). */
  readonly tops: readonly number[];
  /** Of every page. */
  readonly width: number;
  readonly inView: PagesInView;
  readonly testID?: string;
}

//
// Style.
//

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

export const PageColumn: FC<PageColumnProps> = props => {
  const { name, pages, tops, width, inView, testID } = props;
  const count = tops.length - 1;
  const [slowPage, setSlowPage] = useState<number>();
  const waitedFor = pages.has(inView.page) ? undefined : inView.page;

  useEffect(() => {
    if (waitedFor === undefined) return undefined;
    const timer = setTimeout(() => setSlowPage(waitedFor), SLOW_MS);
    return () => clearTimeout(timer);
  }, [waitedFor]);

  const mounted: number[] = [];
  for (let page = Math.max(1, inView.first - MOUNTED_AROUND); page <= Math.min(count, inView.last + MOUNTED_AROUND); page++) {
    mounted.push(page);
  }
  return (
    <All role="none" style={{ h: Math.max(0, tops[count]! - PAGE_GAP) }}>
      {mounted.map(page => {
        const read = pages.get(page);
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
  );
};

const pageReason = (failure: DocumentPageFailure) =>
  failure === "corrupt" ? t`This page is damaged.` : failure === "tooLarge" ? t`This page is too large to preview.` : t`This page can’t be shown.`;
