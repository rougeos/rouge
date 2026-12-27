// One of the two rounded corners that come down under the menu bar over an app in full screen
// (T1639): black outside the desktop's own curve (screen-corners.ts), drawn over the app, which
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
/** The corner's side in points, and the row of black over it that laps onto the bar, so that no
 *  seam shows between them. */
const SIDE = CURVE.e;
const LAP = 1;
/** Pixels a point, and samples a pixel each way. */
const DENSITY = 4;
const SAMPLES = 4;

const pictures = new Map<"start" | "end", DecodedImage | undefined>();

function pictureOf(side: "start" | "end") {
  if (!pictures.has(side)) {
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
        rgba[(y * width + x) * 4 + 3] = Math.round(255 * (1 - covered / (SAMPLES * SAMPLES)));
      }
    }
    const made = decodedImage({ width, height, rgba });
    pictures.set(side, made.kind === "decoded" ? made.image : undefined);
  }
  return pictures.get(side);
}

//
// Props.
//

interface CropCornerProps {
  readonly side: "start" | "end";
}

//
// Style.
//

// It hangs from the lower edge of the bar, which is 28 points tall, lapping onto it by one.
const Picture = tiwi(Image)`
  absolute
  top-[27px]

  ${{
    side: {
      start: "left-0",
      end: "right-0",
    },
  }}
`;

//
// Component.
//

export const CropCorner: FC<CropCornerProps> = props => {
  const { side } = props;
  const picture = pictureOf(side);

  return picture ? (
    <Picture $side={side} source={{ pixels: picture }} fit="fill" isDecorative testID={`full-screen-corner-${side}`} style={{ w: SIDE, h: SIDE + LAP }} />
  ) : null;
};
