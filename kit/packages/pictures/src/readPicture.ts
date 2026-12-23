// One picture, or one page of a PDF, as pixels the framework draws. The base's picture helper
// decodes it in a sandbox made for that one file (os/docs/picture-helper.md); nothing is decoded in
// the app's process, and there is no way to decode without the helper.
import type { OpenFile } from "@rouge-kit/fs";
import { decodedImage, type DecodedImage, type DecodedPixels } from "@rouge-kit/react";
import { log } from "@rouge-kit/react/platform";
import { existsSync } from "node:fs";
import { askedOf, askHelper, helperInFlatpak, type Helper, type Why } from "./helper.ts";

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
   *  settles. Where it is being read does not matter and does not change: it is opened again for the
   *  helper. */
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
  /** Ends the decoding. The answer is then `canceled`, once the helper has ended. One that does not
   *  end is given up 15 s after its start, and can outlive the answer. */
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

/** As `PictureResult`, with the pixels in place of the picture. `noRoom` is not among them, since no
 *  picture is held: `decodedImage` says it, as `tooLarge`. */
export type PixelsResult =
  | (PictureFacts & {
      readonly kind: "pixels";
      /** The caller's alone, as `decodedImage` takes them. Nothing here keeps them, and `rgba` has a
       *  buffer of its own, which can be transferred to a worker. */
      readonly pixels: DecodedPixels;
    })
  | Exclude<PictureResult, { readonly kind: "picture" | "noRoom" }>;

/** Where the base's image has the helper, and where our framework's extension has the same program
 *  for an app in a Flatpak, as the app sees it. */
const HELPER = "/usr/libexec/rouge/picture-helper";
const HELPER_IN_FLATPAK = "/app/lib/kit/libexec/rouge/picture-helper";
const FLATPAK_SPAWN = "/usr/bin/flatpak-spawn";

/**
 * Reads one picture. It answers for any fault of the file or of the helper, and rejects only for a
 * mistake in the caller's code. A caller asks for the picture being looked at at once, and for two
 * thumbnails at a time: in a Flatpak more than that wait for each other, in the order they were
 * asked. A result that came just before `signal` fired is still the caller's: look at the signal
 * before showing it, and release what is not shown.
 */
export async function readPicture(request: PictureRequest): Promise<PictureResult> {
  return readWith(systemHelper(), request);
}

/**
 * Reads one picture as `readPicture` does, and gives its checked pixels instead: for a caller that
 * keeps them and shows them too, with one decoding. `decodedImage` makes the picture to show, and
 * copies them for it. An answer that came just before `signal` fired still has its pixels: look at
 * the signal before storing them. Each answer is width × height × 4 bytes until it is let go of.
 */
export async function readPixels(request: PictureRequest): Promise<PixelsResult> {
  return readPixelsWith(systemHelper(), request);
}

/** How this system starts the helper. There is none outside Linux, and one in a Flatpak only where
 *  the app's framework extension carries it: a decoder without its sandbox is no substitute. */
function systemHelper(): Helper | undefined {
  if (process.platform !== "linux") {
    return undefined;
  }
  if (!existsSync("/.flatpak-info")) {
    return { command: [HELPER], isInFlatpak: false };
  }
  if (!existsSync(HELPER_IN_FLATPAK)) {
    sayOnce("the framework's extension does not have it");
    return undefined;
  }
  if (!existsSync(FLATPAK_SPAWN)) {
    sayOnce("the platform has no flatpak-spawn");
    return undefined;
  }
  return helperInFlatpak(HELPER_IN_FLATPAK);
}

/** Reads with `helper`; with none, there is no decoder on this system. It is a parameter for the
 *  tests alone, which put a program of theirs there: nothing outside this package chooses which
 *  program decodes. So is `givenUpMs`, after which a helper that hangs is given up. */
export async function readPixelsWith(helper: Helper | undefined, request: PictureRequest, givenUpMs?: number): Promise<PixelsResult> {
  if (!helper) {
    // A mistake in the request is told on every system.
    askedOf(request);
    return { kind: request.signal.aborted ? "canceled" : "unsupported" };
  }
  return askHelper(helper, request, helper.isInFlatpak ? sayOnce : sayWhy, givenUpMs);
}

/** `readPicture` with `helper`, for the tests alone too. */
export async function readWith(helper: Helper | undefined, request: PictureRequest, givenUpMs?: number): Promise<PictureResult> {
  const result = await readPixelsWith(helper, request, givenUpMs);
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

/** What can be said: fixed sentences, of which none holds a word of the helper's. */
type Reason = Why | "its pixels are refused" | "the framework's extension does not have it" | "the platform has no flatpak-spawn";

const said = new Set<Reason>();

/** `aside` is there for a developer alone, who sees the first one of each reason. */
function sayWhy(why: Reason, aside = "") {
  const more = aside && !said.has(why) ? `: ${JSON.stringify(aside)}` : "";
  said.add(why);
  log(`[pictures] no picture from the picture helper: ${why}${more}`);
}

/** In a Flatpak most reasons belong to where the app runs, and not to one file: a page of thumbnails
 *  would repeat them. */
function sayOnce(why: Reason, aside?: string) {
  if (!said.has(why)) {
    sayWhy(why, aside);
  }
}
