// The wallpapers to choose from (T372): collections, each with enough pictures for its row to scroll
// sideways (owner, 2026-12-28: "Wallpaper options should have different collections to pick from,
// and there should be enough options in each collection that they scroll horizontally.").
//
// Real photos come first, in a strip of their own: those that `build/wallpapers/manifest.json`
// lists, read once when the canvas starts. The collections after it are drawn stand-ins
// (wallpaperArt.tsx), so that the page can be judged without them.
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { ACCENTS } from "./accents.ts";
import { strings } from "./strings.ts";

//
// Types.
//

/** A drawn stand-in: what it draws, and its colors from the sky (or the ground) to the front. */
export interface Drawing {
  readonly kind: "hills" | "sea" | "city" | "petals" | "plain";
  readonly sky: readonly [string, string];
  readonly far: string;
  readonly near: string;
  readonly sun?: string;
  /** Moves what is drawn sideways, so that no two of a collection have one outline. */
  readonly shift: number;
}

export interface Wallpaper {
  readonly id: string;
  readonly file?: string;
  readonly drawing: Drawing;
}

export interface Collection {
  readonly id: string;
  readonly title: string;
  readonly wallpapers: readonly Wallpaper[];
}

//
// Constants.
//

const draw = (kind: Drawing["kind"], sky: readonly [string, string], far: string, near: string, shift: number, sun?: string): Drawing => ({ kind, sky, far, near, shift, sun });

const DRAWN: readonly { readonly id: string; readonly title: string; readonly drawings: readonly Drawing[] }[] = [
  { id: "landscapes", title: "Landscapes", drawings: [
    draw("hills", ["#F6C98F", "#E98F63"], "#C76B4E", "#4A2438", 0.3, "#FFF1CF"),
    draw("hills", ["#CFE6F2", "#F3E9D7"], "#8FB3B5", "#1F4A4C", 0.62),
    draw("hills", ["#2B2F5B", "#C77A8E"], "#6B4A7D", "#15152E", 0.12, "#FFE3C4"),
    draw("hills", ["#BFD9EE", "#EFF4F6"], "#A7BCCB", "#4C667C", 0.8),
    draw("hills", ["#F2D7B6", "#EBC08C"], "#D89B5C", "#8A4B26", 0.48, "#FFF8E6"),
    draw("hills", ["#0F1B33", "#3C5B77"], "#2B4660", "#081020", 0.7, "#E9F0F5"),
    draw("hills", ["#DDE9D2", "#F4F0D9"], "#9DB982", "#35552F", 0.2),
    draw("hills", ["#E7C4D0", "#F6E3DC"], "#C08FA6", "#553450", 0.9, "#FFF6EE"),
  ] },
  { id: "sea-and-sky", title: "Sea and Sky", drawings: [
    draw("sea", ["#8CC7E8", "#E9F3F5"], "#3F93B8", "#0E4A6B", 0.5, "#FFFFFF"),
    draw("sea", ["#F0A87C", "#F9DDB0"], "#C97B6A", "#3A3558", 0.3, "#FFF3D0"),
    draw("sea", ["#16213E", "#53678F"], "#2F4672", "#0A1022", 0.72, "#F4F0E2"),
    draw("sea", ["#CDEBE6", "#F5F6EC"], "#79C2B8", "#1F7B78", 0.22),
    draw("sea", ["#D7C4E6", "#F8D9D3"], "#9A8CC0", "#40386E", 0.6, "#FFF0E6"),
    draw("sea", ["#6FA6D6", "#C8E1EF"], "#2F6FA8", "#0B2E55", 0.4),
    draw("sea", ["#F7D9A8", "#FBEFD8"], "#E2A66B", "#7A4A3A", 0.82, "#FFFBEF"),
    draw("sea", ["#AEBFCB", "#DDE3E6"], "#7F95A3", "#34454F", 0.15),
  ] },
  { id: "cities", title: "Cities", drawings: [
    draw("city", ["#25305A", "#D98A78"], "#5B4C77", "#161832", 0.1, "#FFE1B8"),
    draw("city", ["#BFD6E6", "#F1EDE4"], "#93A9BA", "#3B5061", 0.45),
    draw("city", ["#0C1226", "#2F3F66"], "#26345A", "#070A16", 0.7),
    draw("city", ["#F3C08B", "#F8E4C4"], "#CE8E6A", "#5E3240", 0.28, "#FFF7E2"),
    draw("city", ["#8FA3B4", "#D5DBDD"], "#74889A", "#27333E", 0.86),
    draw("city", ["#4B2E63", "#E58C8C"], "#7C4A7C", "#1E1230", 0.55, "#FFD9C2"),
    draw("city", ["#CFE3D9", "#F4F1E2"], "#8FB0A2", "#345248", 0.18),
  ] },
  { id: "up-close", title: "Up Close", drawings: [
    draw("petals", ["#F9D9DF", "#F2A9B8"], "#E57F97", "#A9355B", 0.2),
    draw("petals", ["#DCEBC9", "#A9CF8A"], "#6FA85A", "#2C5E33", 0.6),
    draw("petals", ["#FBE6B8", "#F6C567"], "#E99B34", "#9C4E14", 0.4),
    draw("petals", ["#CFE0F7", "#8FB5EC"], "#5583CF", "#23407F", 0.8),
    draw("petals", ["#E6D8F5", "#BCA0E4"], "#8A66C6", "#432A78", 0.1),
    draw("petals", ["#F0E9E0", "#D6C5B2"], "#AD947B", "#57443A", 0.5),
    draw("petals", ["#CDEEEA", "#86D0C9"], "#3FA39D", "#12585A", 0.7),
  ] },
  { id: "colors", title: "Colors", drawings: [
    draw("plain", ["#F4C95D", "#E58A3C"], "", "", 0),
    draw("plain", ["#F08A8A", "#B8436B"], "", "", 0),
    draw("plain", ["#9C8CF0", "#4C3BA8"], "", "", 0),
    draw("plain", ["#6DB7F2", "#2358B8"], "", "", 0),
    draw("plain", ["#7ED9C3", "#1B7F7A"], "", "", 0),
    draw("plain", ["#A8D672", "#3D8A46"], "", "", 0),
    draw("plain", ["#D9D9DC", "#8E8E96"], "", "", 0),
    draw("plain", ["#5A5A62", "#1B1B20"], "", "", 0),
  ] },
];

/** `build/wallpapers`, found from the folder the canvas runs in. */
const FOLDER = (() => {
  for (let d = process.cwd(); ; d = dirname(d)) {
    if (existsSync(join(d, "build/wallpapers"))) {
      return join(d, "build/wallpapers");
    }
    if (dirname(d) === d) {
      return undefined;
    }
  }
})();

/** What `manifest.json` there says of a photo, as far as this page reads it. */
interface Listed {
  readonly file?: string;
  readonly color?: string;
  readonly hex?: string;
  readonly mainColor?: string;
  readonly main_color?: string | { readonly hex?: string; readonly accent?: string };
  readonly accent?: string;
}

/** Where a photo stands in the strip: by its accent, in the picker's order, then by its color's
 *  hue. A color with hardly any hue is a gray, and grays are last. */
const rankOf = (p: Listed): number => {
  const main = typeof p.main_color === "object" ? p.main_color : undefined;
  const hex = main?.hex ?? [p.color, p.hex, p.mainColor, p.main_color].find((c): c is string => typeof c === "string" && c.startsWith("#"));
  const accent = (p.accent ?? main?.accent)?.toLowerCase();
  const at = Object.keys(ACCENTS).findIndex((a) => a.toLowerCase() === accent || (a === "Violet" && accent === "purple") || (a === "Graphite" && accent === "gray"));
  const [r = 0, g = 0, b = 0] = hex != null ? [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)) : [];
  const max = Math.max(r, g, b), spread = max - Math.min(r, g, b);
  const hue = spread === 0 ? 0 : max === r ? ((g - b) / spread + 6) % 6 : max === g ? (b - r) / spread + 2 : (r - g) / spread + 4;
  return (at < 0 ? (spread < 24 ? 9 : 8) : at) * 10 + hue;
};

/** The photos listed there whose files are there, sorted by main color; none where there is no
 *  list, or one that cannot be read (it may be half written). That folder is not in git: how photos
 *  ship, and under which license, is not settled. */
const photos = (): readonly Wallpaper[] => {
  if (FOLDER == null) {
    return [];
  }
  try {
    const read = JSON.parse(readFileSync(join(FOLDER, "manifest.json"), "utf8")) as readonly Listed[] | { readonly photos?: readonly Listed[] };
    const listed = (Array.isArray(read) ? read : (read as { readonly photos?: readonly Listed[] }).photos) ?? [];
    return listed
      .filter((p): p is Listed & { readonly file: string } => p.file != null && existsSync(join(FOLDER, p.file)))
      .sort((a, b) => rankOf(a) - rankOf(b))
      .map((p, i) => ({ id: `photos-${i + 1}`, file: join(FOLDER, p.file), drawing: DRAWN[0]!.drawings[0]! }));
  } catch {
    return [];
  }
};

/** The photos first, in one strip (empty until there are some), then the drawn collections. */
export const COLLECTIONS: readonly Collection[] = [
  { id: "photos", title: strings.photos, wallpapers: photos() },
  ...DRAWN.map(({ id, title, drawings }) => ({ id, title, wallpapers: drawings.map((drawing, i) => ({ id: `${id}-${i + 1}`, drawing })) })),
];

export const FIRST_WALLPAPER = COLLECTIONS[1]!.wallpapers[0]!.id;

export const wallpaperOf = (id: string): Wallpaper =>
  COLLECTIONS.flatMap((c) => c.wallpapers).find((w) => w.id === id) ?? COLLECTIONS[1]!.wallpapers[0]!;
