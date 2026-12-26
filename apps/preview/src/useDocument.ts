import { fstat } from "node:fs";
import { promisify } from "node:util";
import { useLayoutEffect, useMemo, useRef, useState } from "react";
import type { FileFacts, OpenFile } from "@rouge-kit/fs";
import { PICTURE_FORMATS, readPicture, type PictureFacts, type PictureRequest, type PictureResult } from "@rouge-kit/pictures";
import { controller, type ContentSize, type DecodedImage } from "@rouge-kit/react";
import { MissingDocument, sameDocument } from "./documentSource.ts";

// One read-only handle per request. A new selection gets a new source,
// even when the previous document had the same name.
type OpenDocument = (signal: AbortSignal) => Promise<OpenFile & { readonly facts?: FileFacts }>;
export type DocumentController = ({ readonly kind: "loading" | "missing" } | PictureResult) & {
  readonly contentSize?: ContentSize;
  readonly recovery?: { readonly pages: number; readonly isPDF: boolean };
};

// A new page can start while a canceled one winds down. A page waiting
// for a free slot belongs to its own window and opens no file yet.
const waiting = new Set<() => void>();
let active = 0;

function pump() {
  for (const start of waiting) {
    if (active === 2) {
      break;
    }
    waiting.delete(start);
    start();
  }
}

const stat = promisify(fstat);

export const useDocument = controller(function useDocument(
  open: OpenDocument, page: number, size: PictureRequest["size"], read = readPicture, attempt = 0,
  window?: { readonly fit: PictureRequest["size"] | undefined },
): DocumentController {
  const isWindow = window !== undefined;
  const [hint, setHint] = useState<{ open: OpenDocument; content: ContentSize }>();
  const contentSize = hint?.open === open ? hint.content : undefined;
  const [target, setTarget] = useState<{ open: OpenDocument; attempt: number; size: PictureRequest["size"] }>();
  // A deliberate retry starts from the box the reader sees now, even if
  // the previous enlargement failed and the window has since shrunk.
  if (window?.fit && attempt > 0 && (target?.open !== open || target.attempt !== attempt)) {
    setTarget({ open, attempt, size: window.fit });
  }
  const { width, height } = window?.fit && target?.open === open ? target.size : size;
  const request = useMemo(() => ({ open, page, width, height, read, attempt, isWindow }),
    [open, page, width, height, read, attempt, isWindow]);
  const [loaded, setLoaded] = useState<{ request: typeof request; result: DocumentController; version?: FileFacts }>();
  const pending = useRef<Promise<void>>(undefined);
  const displayed = useRef<DecodedImage>(undefined);
  const hasFailed = loaded?.request === request && loaded.result.kind !== "picture";

  // A larger box may still need no more detail, e.g. a wider but shorter
  // viewport or a small photograph already decoded at its original size.
  useLayoutEffect(() => {
    const fit = window?.fit;
    if (!contentSize || !fit || hasFailed) {
      return;
    }
    const ratio = (w: number, h: number) => Math.min(1, Math.ceil(w) / contentSize.width, Math.ceil(h) / contentSize.height);
    if (ratio(fit.width, fit.height) > ratio(width, height)) {
      setTarget({ open, attempt, size: fit });
    }
  }, [open, attempt, contentSize, window?.fit?.width, window?.fit?.height, width, height, hasFailed]);

  useLayoutEffect(() => {
    const cancel = new AbortController();
    const { signal } = cancel;
    let image: DecodedImage | undefined;
    let version: FileFacts | undefined;
    const needsFacts = request.isWindow && !contentSize;

    const load = async (): Promise<DocumentController> => {
      let file;
      try {
        file = await request.open(signal);
      } catch (error) {
        return error instanceof MissingDocument || (error as NodeJS.ErrnoException)?.code === "ENOENT"
          ? { kind: "missing" } : { kind: "failed" };
      }
      try {
        signal.throwIfAborted();
        const before = file.facts ?? await stat(file.fd, { bigint: true });
        signal.throwIfAborted();
        const result = await request.read({
          onFacts: needsFacts ? (facts: PictureFacts) => {
            if (!signal.aborted && facts.page === request.page && facts.format !== "pdf" && facts.original.unit === "pixels") {
              const { width, height } = facts.original;
              setHint({ open, content: { width, height, isProportional: true } });
            }
          } : undefined,
          file, size: { width: request.width, height: request.height }, fit: "contain",
          page: request.page, formats: PICTURE_FORMATS, isBackground: false, signal,
        });
        if (result.kind === "picture") {
          image = result.image;
          if (result.page !== request.page) return { kind: "failed" };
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
      active++;
      // Do not start a fitted read before the retired decoder has stopped
      // and its handle is closed.
      if (request.isWindow && pending.current) {
        await pending.current;
      }
      if (signal.aborted) {
        active--;
        pump();
        return;
      }
      const result = await load().catch(() => ({ kind: "failed" } as const));
      active--;
      if (signal.aborted || result.kind !== "picture") {
        image?.release();
        image = undefined;
      }
      if (!signal.aborted) {
        if (request.isWindow && result.kind === "picture" && result.format !== "pdf") {
          const { width, height } = result.original;
          setHint({ open, content: { width, height, isProportional: true } });
        }
        setLoaded(previous => {
          if (version && previous?.version && previous.request.open === request.open
            && sameDocument(previous.version, version)
            && (result.kind === "noRoom" || result.kind === "tooLarge" || result.kind === "outOfTime"
              || result.kind === "damaged" || result.kind === "failed")) {
            const prior = previous.result;
            const recovery = prior.kind === "picture" ? { pages: prior.pages, isPDF: prior.format === "pdf" } : prior.recovery;
            if (recovery) return { request, result: { ...result, recovery }, version };
          }
          return { request, result, version };
        });
      }
      pump();
    };
    const begin = () => { pending.current = start(); };
    waiting.add(begin);
    pump();
    return () => {
      waiting.delete(begin);
      cancel.abort();
      if (image !== displayed.current) image?.release();
      image = undefined;
    };
  }, [request]);

  // documentSource pins the version across reads. While refining the same
  // image keep its pixels on screen, never across a selection, page or error.
  const refining = isWindow && loaded?.version && loaded.request.open === open && loaded.request.page === page
    && loaded.request.attempt === attempt && loaded.result.kind === "picture" && loaded.result.format !== "pdf";
  const result: DocumentController = loaded?.request === request || refining ? loaded!.result : { kind: "loading" };
  const picture = result.kind === "picture" ? result.image : undefined;
  useLayoutEffect(() => {
    displayed.current = picture;
    return () => {
      picture?.release();
      displayed.current = undefined;
    };
  }, [picture]);
  return contentSize ? { ...result, contentSize } : result;
});
