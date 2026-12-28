// Our approved app icons (kit/design/app-icons) as pixels, for canvas entries: a canvas decodes no
// icon file. One set for every entry that shows apps:
//
//   <Fakes fakes={approvedIconFakes()}><AppIcon icon={approvedIconFile("Files")} size={48} /></Fakes>
//
// The pixels are written by kit/design/app-icons/pixels.py.
import { inflateSync } from "node:zlib";
import { fake, type DecodedImage, type DecodedImageResult, type DecodedPixels } from "@rouge-kit/react";
import type { AppIconFile } from "@rouge-kit/system";
import { decodeAppIcon, silhouette } from "../src/app-icons.ts";
import { useAppIcon } from "../src/useAppIcon.ts";
import { useAppIconVeil } from "../src/useAppIconVeil.ts";
import { APPROVED_ICON_PIXELS } from "./approvedIconPixels.ts";

//
// Types.
//

export type ApprovedApp = keyof typeof APPROVED_ICON_PIXELS;

/** The widths, in pixels, that the set is drawn at. */
export type ApprovedSide = keyof (typeof APPROVED_ICON_PIXELS)[ApprovedApp];

//
// Constants.
//

/** No file is there: the fakes give the picture. */
const FOLDER = "approved";

/** The fakes' pictures, by what they show, so that a render gets the same one again. */
const decoded = new Map<string, DecodedImage>();
const veiled = new WeakMap<DecodedPixels, DecodedImage>();
const plain = new WeakMap<DecodedPixels, DecodedImage>();
const ours = new Map<string, DecodedPixels>();

//
// Icons.
//

/** The picture of a result that must be one. */
function madeOf(result: DecodedImageResult): DecodedImage {
  if (result.kind !== "decoded") {
    throw new Error(`the icon's pixels are refused: ${result.kind}`);
  }
  return result.image;
}

export function approvedIconPixels(app: ApprovedApp, side: ApprovedSide = 128): DecodedPixels {
  const rgba = inflateSync(Buffer.from(APPROVED_ICON_PIXELS[app][side], "base64"));
  return { width: side, height: side, rgba };
}

/** One of ours as a picture, decoded at `side`, for an entry that draws it as it is. */
export function approvedIcon(app: ApprovedApp, side: ApprovedSide = 128): DecodedImage {
  const key = `${app}/${side}`;
  const picture = decoded.get(key) ?? madeOf(decodeAppIcon(approvedIconPixels(app, side)));
  decoded.set(key, picture);
  return picture;
}

/** The file that an entry gives `<AppIcon>` for one of our apps, under `approvedIconFakes`. */
export function approvedIconFile(app: ApprovedApp): AppIconFile {
  return { folder: FOLDER, file: app, stamp: "1" };
}

/** Stands in for the reading of icons: our apps' from the set, and any other file from `others`, by
 *  its name, for an entry's made-up apps. A name in neither is an app whose icon is not read. */
export function approvedIconFakes(others: Readonly<Record<string, DecodedPixels>> = {}) {
  const pixelsOf = ({ folder, file }: AppIconFile) => {
    if (folder !== FOLDER) {
      return others[file];
    }
    const pixels = ours.get(file) ?? approvedIconPixels(file as ApprovedApp);
    ours.set(file, pixels);
    return pixels;
  };
  const pictureOf = (icon: AppIconFile | undefined, pictures: WeakMap<DecodedPixels, DecodedImage>, shape: (of: DecodedPixels) => DecodedPixels) => {
    const pixels = icon && pixelsOf(icon);
    if (!pixels) {
      return undefined;
    }
    const picture = pictures.get(pixels) ?? madeOf(decodeAppIcon(shape(pixels)));
    pictures.set(pixels, picture);
    return picture;
  };
  return [
    fake(useAppIcon, icon => ({ image: pictureOf(icon, plain, pixels => pixels) })),
    fake(useAppIconVeil, icon => ({ image: pictureOf(icon, veiled, silhouette) })),
  ];
}
