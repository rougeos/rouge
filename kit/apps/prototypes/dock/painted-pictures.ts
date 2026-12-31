// The pictures of the made-up files in a pinned folder (T780), painted in code: what Files' own
// thumbnails would show, a photo or a document's first page. Each is painted once, when first asked for.
import { decodedImage, type DecodedImage } from "@rouge-kit/react";

//
// Types.
//

/** A pixel's red, green and blue (0 to 255) at `x`, `y`, each from 0 to 1 across the picture. */
type Paint = (x: number, y: number) => readonly [number, number, number];
export type Scene = "boat" | "poster" | "night" | "garden" | "page";

//
// Constants.
//

const mix = (a: number, b: number, t: number) => a + (b - a) * t;

const SCENES: Record<Scene, { readonly width: number; readonly height: number; readonly paint: Paint }> = {
  boat: { width: 192, height: 128, paint: (x, y) => {
    if (y < 0.66 && y > 0.2 && Math.abs(x - 0.46) < (y - 0.2) * 0.34) {
      return [250, 246, 238];
    }
    if (y >= 0.66 && y < 0.76 && Math.abs(x - 0.46) < 0.24 - (y - 0.66) * 0.8) {
      return [168, 62, 48];
    }
    return y > 0.62 ? [mix(52, 24, y), mix(132, 84, y), mix(170, 128, y)] : [mix(126, 206, y / 0.62), mix(186, 228, y / 0.62), 240];
  } },
  poster: { width: 128, height: 192, paint: (x, y) => {
    if (Math.hypot((x - 0.5) * 0.67, y - 0.42) < 0.2) {
      return [250, 196, 88];
    }
    return y > 0.76 && y < 0.88 && x > 0.14 && x < (y > 0.82 ? 0.6 : 0.86) && Math.floor(y * 34) % 2 === 0 ? [250, 226, 196] : [mix(214, 74, y), mix(74, 30, y), mix(62, 84, y)];
  } },
  night: { width: 192, height: 128, paint: (x, y) => {
    const roof = 0.62 - 0.16 * Math.abs(Math.sin(Math.floor(x * 9) * 1.7));
    if (y > 0.78) {
      return Math.floor(x * 40) % 5 === 0 ? [120, 92, 58] : [18, 26, 48];
    }
    if (y > roof) {
      return Math.floor(x * 48) % 3 === 1 && Math.floor(y * 30) % 2 === 0 ? [246, 196, 108] : [22, 26, 42];
    }
    return [mix(14, 58, y / 0.62), mix(20, 56, y / 0.62), mix(46, 104, y / 0.62)];
  } },
  garden: { width: 192, height: 144, paint: (x, y) => {
    if (y < 0.4) {
      return [mix(150, 214, y / 0.4), mix(202, 230, y / 0.4), 240];
    }
    const flower = Math.hypot((x * 11) % 1 - 0.5, (y * 8) % 1 - 0.5) < 0.24 && y > 0.56;
    return flower ? (Math.floor(x * 11) % 2 === 0 ? [236, 92, 116] : [250, 214, 96]) : [mix(128, 54, y), mix(178, 112, y), mix(84, 50, y)];
  } },
  page: { width: 144, height: 192, paint: (x, y) => {
    const isLine = y > 0.26 && y < 0.88 && Math.floor(y * 40) % 3 === 0 && x > 0.14 && x < (Math.floor(y * 40) % 4 === 3 ? 0.55 : 0.86);
    const isHeading = y > 0.12 && y < 0.17 && x > 0.14 && x < 0.52;
    return isHeading ? [96, 98, 106] : isLine ? [186, 188, 194] : [255, 255, 255];
  } },
};

const painted = new Map<Scene, DecodedImage>();

//
// Functions.
//

export function paintedPicture(scene: Scene): DecodedImage | undefined {
  const { width, height, paint } = SCENES[scene];
  if (!painted.has(scene)) {
    const rgba = new Uint8Array(width * height * 4);
    for (let i = 0; i < width * height; i++) {
      rgba.set([...paint(((i % width) + 0.5) / width, (Math.floor(i / width) + 0.5) / height).map(Math.round), 255], i * 4);
    }
    const made = decodedImage({ width, height, rgba });
    if (made.kind === "decoded") {
      painted.set(scene, made.image);
    }
  }
  return painted.get(scene);
}
