import { useEffect } from "react";
import { useDocumentPages, type DocumentPageFailure, type PageRange, type PageShape } from "@rouge-kit/components";
import { controller, type ImageSource } from "@rouge-kit/react";
import type { OpenPDF } from "./useDocument.ts";

export interface PdfPagesController {
  readonly count: number;
  readonly shapes: ReadonlyMap<number, PageShape>;
  readonly pages: ReadonlyMap<number, ImageSource | "failed">;
  readonly thumbnails: ReadonlyMap<number, ImageSource>;
  readonly failure: DocumentPageFailure | undefined;
}

export const usePdfPages = controller(function usePdfPages(
  opening: OpenPDF, visible: PageRange, thumbnailsInView: PageRange | undefined, zoom: number,
): PdfPagesController {
  const { source, first, original, onReady } = opening;
  // All pages have the first page's width. Allow for a portrait page
  // after a landscape one. Kit limits pixels and owns its page cache.
  const largestPage = { width: original.width, height: Math.max(original.height, 2 * original.width) };
  const reading = useDocumentPages(source, visible, thumbnailsInView, { largestPage, zoom });
  const hasStarted = reading.count !== undefined || reading.failure !== undefined;
  useEffect(() => {
    if (first && hasStarted) {
      onReady();
    }
  }, [first, hasStarted, onReady]);

  const pages = new Map<number, ImageSource | "failed">();
  const thumbnails = new Map<number, ImageSource>();
  for (const [number, page] of reading.pages) {
    pages.set(number, page.kind === "picture" ? { pixels: page.pixels } : "failed");
  }
  for (const [number, pixels] of reading.thumbnails) {
    thumbnails.set(number, { pixels });
  }
  // Display the opening picture only until the shared reader answers.
  if (first && !hasStarted) {
    pages.set(1, { pixels: first });
  }
  return {
    count: reading.count ?? opening.pages,
    shapes: hasStarted ? reading.shapes : new Map([[1, original]]),
    pages, thumbnails, failure: reading.failure,
  };
});
