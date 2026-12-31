// A picture whose pixels are already decoded (docs/images.md, "Decoded pixels"): what an app gets
// from the process that decodes files for it, given to an <Image> or a table's row. The pixels are
// checked and copied to the native module once, when the picture is made; after that the app, the
// batches and the records only name it, and nothing is ever decoded in the app's process.
import { loadHost, log, type HeldPixels } from "./platform.ts";

/** Pixels as they come from where they were decoded. */
export interface DecodedPixels {
  /** Pixels, not points. At most 8192 a side. */
  readonly width: number;
  readonly height: number;
  /** Four bytes a pixel (red, green, blue, alpha; the alpha is straight, not premultiplied), sRGB,
   *  the top row first, with nothing between the rows. Copied: the array may be let go or written
   *  over at once, and writing to it changes no picture. */
  readonly rgba: Uint8Array;
}

/** `corrupt`: a side that is no whole number of pixels, or a length that is not the size's.
 *  `tooLarge`: over 8192 pixels a side or 128 MiB, or over 256 MiB with the process's others. */
export type DecodedImageResult =
  | { readonly kind: "decoded"; readonly image: DecodedImage }
  | { readonly kind: "corrupt" }
  | { readonly kind: "tooLarge" };

/** Makes a picture of decoded pixels, or says why they are refused. They are believed only as far as
 *  their size and length agree, so they may come from a process that is not trusted. */
export function decodedImage(pixels: DecodedPixels): DecodedImageResult {
  const host = loadHost();
  if (!host.putPixels) throw new Error("this native module draws no decoded pixels");
  const held = host.putPixels(pixels.width, pixels.height, pixels.rgba);
  if (typeof held === "string") return { kind: held };
  return { kind: "decoded", image: new DecodedImage(pixels.width, pixels.height, held) };
}

/** A picture made by `decodedImage`, or by `drawOwnSvg` (ownSvg.ts). It is known by the object: a table sends a row again when it is
 *  given another one, so a changed picture is a new object. */
export class DecodedImage {
  readonly width: number;
  readonly height: number;
  readonly #held: HeldPixels;
  #hasWarned = false;

  /** For those two alone. */
  constructor(width: number, height: number, held: HeldPixels) {
    this.width = width;
    this.height = height;
    this.#held = held;
  }

  /** Lets the pixels go now. Without it they go when the object is collected, which for large
   *  pictures shown one after another is later than it could be. What shows the picture keeps it
   *  until its next render; given to an element or a row after this, it draws nothing. */
  release(): void {
    this.#held.release();
  }

  /** Its name in an `image` prop and in a list's records; null once released. */
  toJSON(): { readonly pixels: number } | null {
    const id = this.#held.id;
    if (id > 0) return { pixels: id };
    if (process.env.NODE_ENV !== "production" && !this.#hasWarned) {
      this.#hasWarned = true;
      log(`[react] a decoded image (${this.width} by ${this.height}) is drawn after its release(): nothing is shown for it`);
    }
    return null;
  }
}
