// One of the desktop's rounded corners over an app in full screen (T1639): at the bottom of the
// screen, and at the top either hung from the menu bar as it comes down, or at the screen's edge
// (with Reduce Motion, where the bar does not travel). Black outside the desktop's own curve (screen-corners.ts), drawn over the app, which
// stays where it is. The compositor draws the desktop's corners in the same way, as black pictures
// over the scene.
import type { FC } from "react";
import { decodedImage, Image, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { curveOf, inside } from "./screen-corners.ts";

//
// Constants.
//

/** The radius of the desktop's corners, as the notification center's crop. */
const CURVE = curveOf(16);
/** The corner's side in points, and the row of black beyond its straight edge that laps onto the
 *  bar, so that no seam shows between them; at the screen's own edge it lies outside. */
const SIDE = CURVE.e;
const LAP = 1;
/** Pixels a point, and samples a pixel each way. */
const DENSITY = 4;
const SAMPLES = 4;

const pictures = new Map<string, DecodedImage | undefined>();

function pictureOf(side: "start" | "end", isBottom: boolean) {
  const name = `${side}-${isBottom ? "bottom" : "top"}`;
  if (!pictures.has(name)) {
    const width = SIDE * DENSITY, height = (SIDE + LAP) * DENSITY;
    const rgba = new Uint8Array(width * height * 4);
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        let covered = 0;
        for (let i = 0; i < SAMPLES * SAMPLES; i++) {
          const sx = (x + ((i % SAMPLES) + 0.5) / SAMPLES) / DENSITY;
          const sy = (y + (Math.floor(i / SAMPLES) + 0.5) / SAMPLES) / DENSITY - LAP;
          covered += sy >= 0 && inside(CURVE, side === "start" ? sx : SIDE - sx, sy) ? 1 : 0;
        }
        rgba[((isBottom ? height - 1 - y : y) * width + x) * 4 + 3] = Math.round(255 * (1 - covered / (SAMPLES * SAMPLES)));
      }
    }
    const made = decodedImage({ width, height, rgba });
    pictures.set(name, made.kind === "decoded" ? made.image : undefined);
  }
  return pictures.get(name);
}

//
// Props.
//

interface CropCornerProps {
  readonly side: "start" | "end";
  /** Hung from the bar's lower edge, or at the screen's top or bottom edge. */
  readonly at: "bar" | "top" | "bottom";
}

//
// Style.
//

// The bar is 28 points tall, and the corner hung from it laps onto it by one. One variant for side
// and height together: two that each set an edge do not add up, and the last one wins.
const Picture = tiwi(Image)`
  absolute

  ${{
    place: {
      "bar-start": `
        left-0
        top-[27px]
      `,
      "bar-end": `
        right-0
        top-[27px]
      `,
      "top-start": `
        left-0
        -top-px
      `,
      "top-end": `
        right-0
        -top-px
      `,
      "bottom-start": `
        left-0
        -bottom-px
      `,
      "bottom-end": `
        right-0
        -bottom-px
      `,
    },
  }}
`;

//
// Component.
//

export const CropCorner: FC<CropCornerProps> = props => {
  const { side, at } = props;
  const picture = pictureOf(side, at === "bottom");

  return picture ? (
    <Picture $place={`${at}-${side}`} source={{ pixels: picture }} fit="fill" isDecorative testID={at === "bar" ? `full-screen-corner-${side}` : `full-screen-corner-${at}-${side}`} style={{ w: SIDE, h: SIDE + LAP }} />
  ) : null;
};
