// What is behind a window of the scene, blurred and saturated as the material does it, as pictures
// made once (T1116). Our compositor blurs what is behind a window that moves once, for the motion; a
// live blur here is made again in every frame, which the page cannot keep up with.
import { useContext, useEffect, useState, type ReactNode } from "react";
import { StageContext } from "@rouge-kit/canvas";
import { controller, decodedImage, renderPicture, type DecodedImage } from "@rouge-kit/react";
import { MATERIAL_RECIPE } from "../materials/material.ts";
import { AREA_H } from "../dock/dock-geometry.ts";
import { DESK_W } from "./layout.ts";

//
// Constants.
//

/** How far past the window the blur reads: three times its radius. */
const REACH = 3 * MATERIAL_RECIPE.radius;
/** Just below whole: off screen a backdrop blur is drawn only in what is drawn as one layer. */
const AS_A_LAYER = 0.999;

//
// Types.
//

/** A window's place on the desktop's area, in points. */
export interface Place {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

/** The two pictures: a component is not told which appearance it is drawn in, so both are shown and
 *  the style picks one. One pixel a point: a blur this wide holds nothing finer. */
export interface BackdropPicture {
  readonly light: DecodedImage;
  readonly dark: DecodedImage;
}

//
// Making them.
//

/** The pictures being made, and those made: a window that opens again has its own in its first frame. */
const making = new Map<string, Promise<void>>();
const made = new Map<string, BackdropPicture>();

/** The part of `behind` under `place`, blurred with what is around it on the desktop and then cut.
 *  A color saturated past full red, green or blue stops there, where a live blur goes on: over a warm
 *  wallpaper the window's chrome is a little less red. */
const blurred = async (behind: ReactNode, place: Place, appearance: "light" | "dark"): Promise<DecodedImage> => {
  const left = Math.max(0, place.x - REACH), top = Math.max(0, place.y - REACH);
  const width = Math.min(DESK_W, place.x + place.w + REACH) - left, height = Math.min(AREA_H, place.y + place.h + REACH) - top;
  const picture = await renderPicture(
    <view role="none" style={{ w: width, h: height }}>
      <view role="none" style={{ abs: [0, 0], w: width, h: height, opacity: AS_A_LAYER }}>
        <view role="none" style={{ abs: [-left, -top], w: DESK_W, h: AREA_H }}>{behind}</view>
        <view role="none" style={{ abs: [0, 0], w: width, h: height, bblur: MATERIAL_RECIPE.radius, bsat: MATERIAL_RECIPE.saturation }} />
      </view>
    </view>,
    { width, height, scale: 1, appearance },
  );
  const rgba = new Uint8Array(place.w * place.h * 4);
  for (let y = 0, to = 0; y < place.h; y++) {
    let from = ((y + place.y - top) * picture.width + place.x - left) * 4;
    for (let x = 0; x < place.w; x++, from += 4, to += 4) {
      rgba[to] = picture.pixels[from + 2]!;
      rgba[to + 1] = picture.pixels[from + 1]!;
      rgba[to + 2] = picture.pixels[from]!;
      rgba[to + 3] = 255;
    }
  }
  const image = decodedImage({ width: place.w, height: place.h, rgba });
  if (image.kind !== "decoded") throw new Error(`the backdrop's picture was refused: ${image.kind}`);
  return image.image;
};

//
// Hook.
//

/** The pictures of `behind` under `place`, kept by `key`; undefined while they are made, and with no
 *  key, for a window that nothing shows through. */
export const useBackdropPicture = controller(function useBackdropPicture(key: string | undefined, behind: ReactNode, place: Place): BackdropPicture | undefined {
  // A picture's tree is one of its own: the canvas's data does not reach it by itself.
  const stage = useContext(StageContext);
  const [, setCount] = useState(0);
  useEffect(() => {
    if (key === undefined || made.has(key)) return;
    let isCurrent = true;
    if (!making.has(key)) {
      const tree = <StageContext.Provider value={stage}>{behind}</StageContext.Provider>;
      making.set(key, Promise.all([blurred(tree, place, "light"), blurred(tree, place, "dark")]).then(([light, dark]) => { made.set(key, { light, dark }); }));
    }
    void making.get(key)!.then(() => { if (isCurrent) setCount(count => count + 1); });
    return () => { isCurrent = false; };
  }, [key]);
  return key === undefined ? undefined : made.get(key);
});
