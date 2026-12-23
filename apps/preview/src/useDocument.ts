import { fstat } from "node:fs";
import type { FileHandle } from "node:fs/promises";
import { promisify } from "node:util";
import { useLayoutEffect, useMemo, useState } from "react";
import { controller, type DecodedImage } from "@rouge-kit/react";

// Private until Kit publishes the T681 types. The source supplies a new
// read-only handle per request. A new selection gets a new source, even
// when the previous document had the same name.
type OpenFile = Pick<FileHandle, "fd" | "close">;
type OpenDocument = (signal: AbortSignal) => Promise<OpenFile>;
type Size = { readonly width: number; readonly height: number };
const formats = ["jpeg", "png", "webp", "avif", "gif", "jxl", "tiff", "bmp", "svg", "pdf"] as const;
type PictureFormat = typeof formats[number];
type PictureResult =
  | { readonly kind: "picture"; readonly image: DecodedImage; readonly format: PictureFormat;
      readonly original: Size & { readonly unit: "pixels" | "points" };
      readonly page: number; readonly pages: number }
  | { readonly kind: "noSuchPage"; readonly pages: number }
  | { readonly kind: "unsupported" | "damaged" | "locked" | "tooLarge" | "outOfTime" | "failed" | "canceled" };

type ReadPicture = (request: {
  readonly file: OpenFile;
  readonly size: Size;
  readonly fit: "contain";
  readonly page: number;
  readonly formats: readonly PictureFormat[];
  readonly isBackground: false;
  readonly signal: AbortSignal;
}) => Promise<PictureResult>;

export type DocumentController = { readonly kind: "loading" } | PictureResult;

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
  open: OpenDocument, page: number, size: Size, readPicture: ReadPicture,
): DocumentController {
  const { width, height } = size;
  const request = useMemo(() => ({ open, page, width, height, readPicture }), [open, page, width, height, readPicture]);
  const [loaded, setLoaded] = useState<{ request: typeof request; result: PictureResult }>();

  useLayoutEffect(() => {
    const cancel = new AbortController();
    const { signal } = cancel;
    let image: DecodedImage | undefined;

    const load = async (): Promise<PictureResult> => {
      const file = await request.open(signal);
      try {
        signal.throwIfAborted();
        const before = await stat(file.fd, { bigint: true });
        signal.throwIfAborted();
        const result = await request.readPicture({
          file, size: { width: request.width, height: request.height }, fit: "contain",
          page: request.page, formats, isBackground: false, signal,
        });
        if (result.kind === "picture") {
          image = result.image;
          signal.throwIfAborted();
          const after = await stat(file.fd, { bigint: true });
          if (before.dev !== after.dev || before.ino !== after.ino || before.size !== after.size
            || before.mtimeNs !== after.mtimeNs || before.ctimeNs !== after.ctimeNs
            || result.page !== request.page) {
            return { kind: "failed" };
          }
        }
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
        setLoaded({ request, result });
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
