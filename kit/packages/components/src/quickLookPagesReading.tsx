// The reading of one PDF's pages, for as long as the panel needs it (quickLook.tsx): it draws nothing.
// As QuickLookReading, which reads a picture: mounted for the item waited for and kept for the one on
// screen, each keyed by its item's id. Unmounted, the file is closed and every page let go.
import { useLayoutEffect, type FC } from "react";
import type { QuickLookItem } from "./quickLook.tsx";
import { useQuickLookPages } from "./useQuickLookPages.ts";
import type { DocumentPagesController } from "./useDocumentPages.ts";
import type { PageRange } from "./pageLayout.ts";

//
// Props.
//

interface QuickLookPagesReadingProps {
  readonly item: QuickLookItem;
  readonly inView: PageRange;
  /** Of the thumbnails, while they show. */
  readonly thumbnailsInView: PageRange | undefined;
  /** The first page is there, or why there is none; then each time the pages change. */
  readonly onRead: (pages: DocumentPagesController) => void;
}

//
// Component.
//

export const QuickLookPagesReading: FC<QuickLookPagesReadingProps> = props => {
  const { item, inView, thumbnailsInView, onRead } = props;
  const pages = useQuickLookPages(item, inView, thumbnailsInView);

  // Before the frame, as a picture is told.
  useLayoutEffect(() => {
    if (pages.count !== undefined || pages.failure) {
      onRead(pages);
    }
  }, [pages]);

  return undefined;
};
