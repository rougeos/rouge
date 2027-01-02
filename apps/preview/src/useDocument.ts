import { fstat } from "node:fs";
import { promisify } from "node:util";
import { useLayoutEffect, useMemo, useRef, useState } from "react";
import type { PageSource } from "@rouge-kit/components";
import type { FileFacts, OpenFile } from "@rouge-kit/fs";
import { PICTURE_FORMATS, readPicture, type PictureFacts, type PictureRequest, type PictureResult } from "@rouge-kit/pictures";
import { controller, type ContentSize, type DecodedImage } from "@rouge-kit/react";
import { MissingDocument, sameDocument } from "./documentSource.ts";
import { pdfContentSize } from "./pdfContentSize.ts";
import { pictureSize } from "./pictureSize.ts";

// One read-only handle per request. A new selection gets a new source,
// even when the previous document had the same name.
type OpenDocument = (signal: AbortSignal) => Promise<OpenFile & { readonly facts?: FileFacts }>;
export interface OpenPDF {
  readonly kind: "pdf";
  readonly source: PageSource;
  readonly original: PictureFacts["original"];
  readonly pages: number;
  readonly contentSize?: ContentSize;
  readonly first: DecodedImage | undefined;
  readonly onReady: () => void;
}

type DocumentResult = ({ readonly kind: "loading" | "missing" } | PictureResult) & {
  readonly contentSize?: ContentSize;
  readonly recovery?: { readonly pages: number; readonly isPDF: boolean };
};

export type DocumentController = DocumentResult | OpenPDF;

// A new page can start while a canceled one winds down. A page waiting
// for a free slot belongs to its own window and opens no file yet.
const waiting = new Set<() => void>();
let active = 0;
let nextPDF = 1;

function pump() {
  for (const start of waiting) {
    if (active === 2) {
      break;
    }
    start();
  }
}

const stat = promisify(fstat);

export const useDocument = controller(function useDocument(
  open: OpenDocument, requestedPage: number | undefined, size: PictureRequest["size"], read = readPicture, attempt = 0,
  window?: { readonly fit: PictureRequest["size"] | undefined },
  detail?: number, // Display pixels per original point, after the view settles.
): DocumentController {
  // A document opens with its first picture. Once identified, a PDF
  // belongs to the shared reader, including sharper reads after a zoom.
  const page = requestedPage ?? 1;
  const isDocument = requestedPage === undefined;
  const isWindow = window !== undefined;
  const [hint, setHint] = useState<{ open: OpenDocument; original: PictureFacts["original"]; content: ContentSize }>();
  const opening = hint?.open === open ? hint : undefined;
  const contentSize = opening?.content;
  // Going back to a page is a new visit. Its old pixels were released
  // on departure, even if the intervening page has not loaded yet.
  const visit = useMemo(() => ({ open, page, read, attempt, isWindow, isDocument }), [open, page, read, attempt, isWindow, isDocument]);
  const initial = useMemo(() => ({ visit, width: size.width, height: size.height }), [visit, size.width, size.height]);
  const [target, setTarget] = useState<typeof initial>();
  // A deliberate retry uses the box visible now, even if the window shrank.
  if (window?.fit && attempt > 0 && target?.visit !== visit) {
    setTarget({ visit, width: window.fit.width, height: window.fit.height });
  }
  const [loaded, setLoaded] = useState<{
    request: typeof initial;
    result: DocumentResult;
    version?: FileFacts;
    source?: PageSource;
  }>();
  const [taken, setTaken] = useState<typeof initial>();
  const pdf = loaded?.request.visit === visit && loaded.source ? loaded : undefined;
  // After the first settlement, density changes apply to the page itself,
  // even if the window is much larger than the page.
  const request = pdf ? pdf.request : target?.visit === visit ? target
    : detail !== undefined && loaded?.request.visit === visit ? loaded.request : initial;
  const pending = useRef(0);
  const displayed = useRef<DecodedImage>(undefined);
  const hasFailed = loaded?.request === request && loaded.result.kind !== "picture";
  const current = loaded?.version && loaded.request.visit === visit && loaded.result.kind === "picture"
    ? loaded.result : undefined;

  // A pan needs no new pixels. For a zoom, compare the whole page at the
  // settled scale to both the displayed picture and any read in flight.
  useLayoutEffect(() => {
    // The window's limit is independent of how many pixels a page needs.
    // Only page one can use its opening dimensions before the picture arrives.
    const original = current?.original ?? (visit.page === 1 ? opening?.original : undefined);
    // An early PDF measurement must not cancel the opening decode.
    // The shared reader handles the actual display size after that.
    if (!original || hasFailed || (visit.isDocument && original.unit === "points")) {
      return;
    }
    const wanted = detail === undefined ? window?.fit : { width: original.width * detail, height: original.height * detail };
    if (!wanted) {
      return;
    }
    const isRaster = original.unit === "pixels" && current?.format !== "svg";
    // Match readPicture's rounding at fractional display scales.
    const ratio = ({ width, height }: PictureRequest["size"]) => Math.min(
      isRaster ? 1 : Infinity,
      Math.max(1, Math.ceil(width - 0.001)) / original.width,
      Math.max(1, Math.ceil(height - 0.001)) / original.height,
    );
    const needed = ratio(wanted);
    if (current && loaded && ratio(current.image) >= needed) {
      // Returning to the displayed resolution retires a larger pending
      // read, without opening the file again.
      if (request !== loaded.request) {
        setTarget(loaded.request);
      }
    } else if (needed > ratio(request)) {
      setTarget({ visit, width: wanted.width, height: wanted.height });
    }
  }, [visit, request, loaded, current, opening, window?.fit?.width, window?.fit?.height, detail, hasFailed]);

  useLayoutEffect(() => {
    if (request === loaded?.request) {
      return;
    }
    const { open, page, read, isWindow } = request.visit;
    const cancel = new AbortController();
    const { signal } = cancel;
    let image: DecodedImage | undefined;
    let version: FileFacts | undefined;
    const needsFacts = isWindow && page === 1 && !contentSize;

    const openingSize = (facts: PictureFacts) => {
      if (signal.aborted || facts.page !== page) {
        return;
      }
      const { original } = facts;
      if (facts.format === "pdf" && original.unit === "points") {
        setHint({ open, original, content: pdfContentSize(original) });
      } else if (facts.format !== "pdf" && original.unit === "pixels") {
        setHint({ open, original, content: { width: original.width, height: original.height, isProportional: true } });
      }
    };

    const load = async (): Promise<DocumentResult> => {
      let file;
      try {
        file = await open(signal);
      } catch (error) {
        return error instanceof MissingDocument || (error as NodeJS.ErrnoException)?.code === "ENOENT"
          ? { kind: "missing" } : { kind: "failed" };
      }
      try {
        signal.throwIfAborted();
        // Node's reading, not the facts Kit gave with the handle: Node reads an inode number as signed
        // and Kit as unsigned, and a document portal's numbers use the high bit half the time. What is
        // compared here and by the page reader must be Node's on both sides.
        const before = await stat(file.fd, { bigint: true });
        signal.throwIfAborted();
        // A JPEG or PNG says its size itself, before any helper has started. A PDF's page does not:
        // its size is the helper's facts.
        const size = needsFacts ? await pictureSize(file.fd).catch(() => undefined) : undefined;
        signal.throwIfAborted();
        if (size) {
          setHint({ open, original: { ...size, unit: "pixels" }, content: { ...size, isProportional: true } });
        }
        const result = await read({
          onFacts: needsFacts && !size ? openingSize : undefined,
          file, size: { width: request.width, height: request.height }, fit: "contain",
          page, formats: PICTURE_FORMATS, isBackground: false, signal,
        });
        if (result.kind === "picture") {
          image = result.image;
          if (result.page !== page) return { kind: "failed" };
        }
        // Even a failed render may keep navigation. Check the document
        // again before letting the viewer offer another page or scale.
        signal.throwIfAborted();
        const after = await stat(file.fd, { bigint: true });
        if (!sameDocument(before, after)) return { kind: "failed" };
        version = before;
        return result;
      } finally {
        await file.close();
      }
    };

    const start = async () => {
      // Leave the fitted request queued until this window's old handle
      // closes. Another window can use the free slot in the meantime.
      if (isWindow && pending.current > 0) {
        return;
      }
      waiting.delete(start);
      active++;
      pending.current++;
      const result = await load().catch(() => ({ kind: "failed" } as const));
      pending.current--;
      active--;
      if (signal.aborted || result.kind !== "picture") {
        image?.release();
        image = undefined;
      }
      if (!signal.aborted) {
        if (needsFacts && result.kind === "picture") {
          openingSize(result);
        }
        // Every PDF opening has its own showing, even at the same path.
        const source = request.visit.isDocument && version && result.kind === "picture" && result.format === "pdf"
          ? { id: String(nextPDF++), open, expected: version } : undefined;
        setLoaded(previous => {
          if (version && previous?.version && previous.request.visit.open === open
            && sameDocument(previous.version, version)
            && (result.kind === "noRoom" || result.kind === "tooLarge" || result.kind === "outOfTime"
              || result.kind === "damaged" || result.kind === "failed")) {
            const prior = previous.result;
            const recovery = prior.kind === "picture" ? { pages: prior.pages, isPDF: prior.format === "pdf" } : prior.recovery;
            if (recovery) return { request, result: { ...result, recovery }, version };
          }
          return { request, result, version, source };
        });
      }
      pump();
    };
    waiting.add(start);
    pump();
    // End this request while displayed still owns the opening picture.
    // The display effect below releases it when the reader takes over.
    return () => {
      waiting.delete(start);
      cancel.abort();
      if (image !== displayed.current) image?.release();
      image = undefined;
    };
  }, [request, taken]);

  // documentSource pins the version across reads. While refining the same
  // image keep its pixels on screen, never across a selection, page or error.
  const isRefining = isWindow || detail !== undefined;
  const result: DocumentResult = loaded?.request === request ? loaded.result
    : isRefining && current ? current : { kind: "loading" };
  const picture = result.kind === "picture" && taken !== request ? result.image : undefined;
  useLayoutEffect(() => {
    displayed.current = picture;
    return () => {
      picture?.release();
      displayed.current = undefined;
    };
  }, [picture]);
  if (pdf?.source && result.kind === "picture") {
    return {
      kind: "pdf", original: result.original, pages: result.pages, contentSize,
      source: pdf.source,
      first: picture, onReady: () => setTaken(request),
    };
  }
  return contentSize ? { ...result, contentSize } : result;
});
