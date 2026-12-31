// A picture of a drawing that the interface's own code wrote as an SVG: an icon in colors
// (docs/images.md, "Our own drawings"). Apart from the package's main entry, since it is for the
// component library and not for an app's pictures.
import { DecodedImage } from "./decodedImage.ts";
import { loadHost } from "./platform.ts";

/** Draws a square drawing at `side` pixels a side, before it returns and on this thread, so that a row
 *  can show it in its first frame. A folder takes under half a millisecond at 40 pixels and about nine
 *  at 240.
 *
 *  Never for a file, or for text that came from outside: that is `readPicture`'s (@rouge-kit/pictures),
 *  which decodes in a process of its own. What is longer than our drawings are, or is no such drawing,
 *  throws. */
export function drawOwnSvg(svg: string, side: number): DecodedImage {
  const host = loadHost();
  if (!host.drawOwnSvg) throw new Error("this native module draws none of our own drawings");
  return new DecodedImage(side, side, host.drawOwnSvg(svg, side));
}
