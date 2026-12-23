// One picture, or one page of a PDF, as pixels the framework draws. The base's picture helper
// decodes it in a sandbox made for that one file (os/docs/picture-helper.md); nothing is decoded in
// the app's process, and there is no way to decode without the helper.
import type { OpenFile } from "@rouge-kit/fs";
import { decodedImage, type DecodedImage } from "@rouge-kit/react";
import { log } from "@rouge-kit/react/platform";
import { existsSync } from "node:fs";
import { askedOf, readPixels } from "./helper.ts";

/** What a file can be, told by its bytes and not by its name. */
export type PictureFormat = "jpeg" | "png" | "webp" | "avif" | "gif" | "jxl" | "tiff" | "bmp" | "svg" | "pdf";

/** Every format, for a viewer. A list of files names the ones it wants. */
export const PICTURE_FORMATS: readonly PictureFormat[] = ["jpeg", "png", "webp", "avif", "gif", "jxl", "tiff", "bmp", "svg", "pdf"];

/** What a file says of itself, known before its picture is decoded. */
export interface PictureFacts {
  readonly format: PictureFormat;
  /** The file's own size, upright. A PDF page's is in points and may have decimals. */
  readonly original: { readonly width: number; readonly height: number; readonly unit: "pixels" | "points" };
  readonly page: number;
  readonly pages: number;
}

export interface PictureRequest {
  /** Open for reading. It stays the caller's: never closed here, and kept open until the call
   *  settles. Where it is being read does not matter. */
  readonly file: OpenFile;
  /** The size drawn, in display pixels: points times the window's scale. Rounded up. */
  readonly size: { readonly width: number; readonly height: number };
  /** `contain`: the whole picture inside the size, never enlarged if it is made of pixels. `cover`:
   *  exactly the size, cropped at its center. */
  readonly fit: "contain" | "cover";
  /** From 1, which is the default. */
  readonly page?: number;
  /** The formats taken. Another one is `unsupported`, and no decoder is started for it. */
  readonly formats: readonly PictureFormat[];
  /** True for every thumbnail, false for the picture being looked at. */
  readonly isBackground: boolean;
  /** Ends the decoding. The answer is then `canceled`, once nothing of it runs any more. */
  readonly signal: AbortSignal;
  /** Told once, as soon as the file has said what it is, before its picture is decoded: for a
   *  window that takes its size from it. It is told before the call settles for every picture,
   *  also one that is there at once, so an app needs only this one path. Not told when the facts
   *  are not known, nor once `signal` has fired. Start no decoding and no request from inside it.
   *  It can be a second read of the file, so its size is a hint for the window: where the
   *  picture's own differs, the picture's is right. */
  readonly onFacts?: (facts: PictureFacts) => void;
}

export type PictureResult =
  | (PictureFacts & {
      readonly kind: "picture";
      /** The caller's: `release()` it when nothing shows it. */
      readonly image: DecodedImage;
    })
  | { readonly kind: "noSuchPage"; readonly pages: number }
  /** The app holds too many decoded pictures: no fault of the file. Release some and ask again. */
  | { readonly kind: "noRoom" }
  /** `failed` says nothing sure about the file: no sandbox, or an answer that does not check out. */
  | { readonly kind: "unsupported" | "damaged" | "locked" | "tooLarge" | "outOfTime" | "failed" | "canceled" };

const HELPER = "/usr/libexec/rouge/picture-helper";

/**
 * Reads one picture. It answers for any fault of the file or of the helper, and rejects only for a
 * mistake in the caller's code. It keeps no queue: a caller asks for the picture being looked at at
 * once, and for two thumbnails at a time. A result that came just before `signal` fired is still the
 * caller's: look at the signal before showing it, and release what is not shown.
 */
export async function readPicture(request: PictureRequest): Promise<PictureResult> {
  // There is no helper outside Linux, and in a Flatpak it is reached another way, which is not
  // written yet (docs/proposals/pictures.md, section 5).
  return readWith(process.platform === "linux" && !existsSync("/.flatpak-info") ? HELPER : undefined, request);
}

/** Reads with the helper at `path`; with none, there is no decoder on this system. The path is a
 *  parameter for the tests alone, which put a program of theirs there: nothing outside this package
 *  chooses which program decodes. So is `givenUpMs`, after which a helper that hangs is given up. */
export async function readWith(path: string | undefined, request: PictureRequest, givenUpMs?: number): Promise<PictureResult> {
  const { signal } = request;
  if (path === undefined) {
    // A mistake in the request is told on every system.
    askedOf(request);
    return { kind: signal.aborted ? "canceled" : "unsupported" };
  }
  const result = await readPixels(path, request, sayWhy, givenUpMs);
  if (result.kind !== "pixels") {
    return result;
  }
  const { pixels, format, original, page, pages } = result;
  const made = decodedImage(pixels);
  if (made.kind === "decoded") {
    return { kind: "picture", image: made.image, format, original, page, pages };
  }
  if (made.kind === "tooLarge") {
    // The size was checked against the limits of one picture, so only the total is left.
    return { kind: "noRoom" };
  }
  sayWhy("its pixels are refused");
  return { kind: "failed" };
}

function sayWhy(why: string) {
  log(`[pictures] no picture from the picture helper: ${why}`);
}
