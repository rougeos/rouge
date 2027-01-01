// Icons of made-up apps, as full squares of pixels: the library gives each our tile's shape, as it does
// for any app's icon. For the canvas only.
import { inflateSync } from "node:zlib";
import { decodeAppIcon } from "@rouge-kit/components";
import type { DecodedImage } from "@rouge-kit/react";
import leaf from "./samplePictures/icon-leaf.b64.txt?raw";
import pages from "./samplePictures/icon-pages.b64.txt?raw";
import ruler from "./samplePictures/icon-ruler.b64.txt?raw";
import star from "./samplePictures/icon-star.b64.txt?raw";

const SIDE = 192;
const PIXELS = { leaf, pages, ruler, star };

export function sampleDrawnIcon(name: keyof typeof PIXELS): DecodedImage | undefined {
  const result = decodeAppIcon({ width: SIDE, height: SIDE, rgba: inflateSync(Buffer.from(PIXELS[name], "base64")) });
  return result.kind === "decoded" ? result.image : undefined;
}
