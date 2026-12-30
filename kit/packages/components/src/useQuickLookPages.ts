// The pages of the PDF a Quick Look panel shows (T102, T1062): the shared reading of a document's
// pages (useDocumentPages.ts), at the size the panel draws them. The panel keys the part that calls it
// by the item's id.
import { readPicture } from "@rouge-kit/pictures";
import { controller } from "@rouge-kit/react";
import type { PageRange } from "./pageLayout.ts";
import type { QuickLookItem } from "./quickLook.tsx";
import { LARGEST_PAGE } from "./quickLookSize.ts";
import { useDocumentPagesReadBy, type DocumentPagesController } from "./useDocumentPages.ts";

//
// Controller.
//

export const useQuickLookPages = controller(function useQuickLookPages(
  item: QuickLookItem, inView: PageRange, thumbnailsInView: PageRange | undefined,
): DocumentPagesController {
  return usePagesReadBy(item, inView, thumbnailsInView, readPicture);
});

/** The controller with another reader in place of the system's: for the tests, and for a canvas,
 *  which have no picture helper. */
export function usePagesReadBy(
  item: QuickLookItem, inView: PageRange, thumbnailsInView: PageRange | undefined, read: typeof readPicture,
): DocumentPagesController {
  return useDocumentPagesReadBy(item, inView, thumbnailsInView, read, { largestPage: LARGEST_PAGE });
}
