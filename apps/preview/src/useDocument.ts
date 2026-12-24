import { fstat } from "node:fs";
import { promisify } from "node:util";
import { useLayoutEffect, useMemo, useState } from "react";
import type { FileFacts, OpenFile } from "@rouge-kit/fs";
import { PICTURE_FORMATS, readPicture, type PictureRequest, type PictureResult } from "@rouge-kit/pictures";
import { controller, type DecodedImage } from "@rouge-kit/react";
import { MissingDocument, sameDocument } from "./documentSource.ts";

// One read-only handle per request. A new selection gets a new source,
// even when the previous document had the same name.
type OpenDocument = (signal: AbortSignal) => Promise<OpenFile & { readonly facts?: FileFacts }>;
export type DocumentController = ({ readonly kind: "loading" | "missing" } | PictureResult) & {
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
): DocumentController {
  const { width, height } = size;
  const request = useMemo(() => ({ open, page, width, height, read, attempt }),
    [open, page, width, height, read, attempt]);
  const [loaded, setLoaded] = useState<{ request: typeof request; result: DocumentController; version?: FileFacts }>();

  useLayoutEffect(() => {
    const cancel = new AbortController();
    const { signal } = cancel;
    let image: DecodedImage | undefined;
    let version: FileFacts | undefined;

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
      const result = await load().catch(() => ({ kind: "failed" } as const));
      active--;
      if (signal.aborted || result.kind !== "picture") {
        image?.release();
        image = undefined;
      }
      if (!signal.aborted) {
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
    waiting.add(start);
    pump();
    return () => {
      waiting.delete(start);
      cancel.abort();
      image?.release();
      image = undefined;
    };
  }, [request]);

  // Effects run after a render. Never let an old picture or old page
  // count appear for even that first render of another selection.
  return loaded?.request === request ? loaded.result : { kind: "loading" };
});
