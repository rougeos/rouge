// The photos to choose from (T2788), as `build/wallpapers/manifest.json` lists them: that folder is
// not in git, so there are none where it is not.
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";

export interface ListedPhoto {
  readonly path: string;
  /** The accent color it goes with: the heading it is under. */
  readonly color: string;
  /** Its number among its color's photos: with the color, how the owner names it. */
  readonly place: number;
  readonly name: string;
  /** Its main color, painted until it is there. */
  readonly tint: string;
  readonly width: number;
  readonly height: number;
  readonly isSuggested: boolean;
}

/** The order of the accent chooser; the manifest calls Violet and Graphite these. */
const COLORS = ["Yellow", "Orange", "Red", "Pink", "Purple", "Blue", "Teal", "Green", "Gray"];

/** The ten suggested in T2788's thread, iteration 1. */
const SUGGESTED = [
  "pink-1-pink-evening-sky",
  "blue-4-crescent-moon",
  "blue-2-above-the-clouds",
  "purple-2-dusk-over-peaks",
  "orange-1-merzouga-dunes",
  "green-1-foggy-slopes",
  "gray-1-still-water-net",
  "red-1-red-desert",
  "teal-1-shore-from-above",
  "yellow-1-dunes-at-sunrise",
];

interface Manifest {
  readonly photos: readonly { readonly file: string; readonly accent: string; readonly hex: string; readonly width: number; readonly height: number }[];
}

/** `build/wallpapers`, found from the folder the canvas runs in. */
const folder = (): string | undefined => {
  for (let d = process.cwd(); ; d = dirname(d)) {
    if (existsSync(join(d, "build/wallpapers/manifest.json"))) {
      return join(d, "build/wallpapers");
    }
    if (dirname(d) === d) {
      return undefined;
    }
  }
};

/** The photos, sorted by color and then by place. */
export const listedPhotos = (): readonly ListedPhoto[] => {
  const from = folder();
  if (from == null) {
    return [];
  }
  const { photos } = JSON.parse(readFileSync(join(from, "manifest.json"), "utf8")) as Manifest;
  return photos
    .filter((p) => existsSync(join(from, p.file)))
    .map((p) => {
      // "pink-3-cherry-blossom.jpg": the color, the place, then the name.
      const id = p.file.replace(/\.[a-z]+$/, "");
      const [, place = "0", ...words] = id.split("-");
      const name = words.join(" ");
      return {
        path: join(from, p.file),
        color: p.accent,
        place: Number(place),
        name: name.charAt(0).toUpperCase() + name.slice(1),
        tint: p.hex,
        width: p.width,
        height: p.height,
        isSuggested: SUGGESTED.includes(id),
      };
    })
    .sort((a, b) => COLORS.indexOf(a.color) - COLORS.indexOf(b.color) || a.place - b.place);
};
