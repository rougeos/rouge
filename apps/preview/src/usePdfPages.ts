import { useEffect } from "react";
import { useDocumentPages, type DocumentPage, type DocumentPageFailure, type PageRange, type PageShape } from "@rouge-kit/components";
import { controller, type ImageSource } from "@rouge-kit/react";
import type { OpenPDF } from "./useDocument.ts";

export interface PdfPagesController {
  readonly count: number;
  readonly shapes: ReadonlyMap<number, PageShape>;
  readonly pages: ReadonlyMap<number, DocumentPage>;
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

  // Display the opening picture only until the shared reader answers.
  return {
    count: reading.count ?? opening.pages,
    shapes: hasStarted ? reading.shapes : new Map([[1, original]]),
    pages: first && !hasStarted ? new Map([[1, { kind: "picture", pixels: first, size: original }]]) : reading.pages,
    thumbnails: new Map(Array.from(reading.thumbnails, ([number, pixels]) => [number, { pixels }])),
    failure: reading.failure,
  };
});
