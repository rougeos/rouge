// Our approved app icons (kit/design/app-icons) as pixels, for canvas entries: a canvas decodes no
// icon file. One set for every entry that shows apps:
//
//   <Fakes fakes={approvedIconFakes()}><AppIcon icon={approvedIconFile("Files")} size={48} /></Fakes>
//
// The pixels are written by kit/design/app-icons/pixels.py.
import { inflateSync } from "node:zlib";
import { fake, type DecodedImage, type DecodedPixels } from "@rouge-kit/react";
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

const decoded = new Map<string, DecodedImage>();

//
// Icons.
//

export function approvedIconPixels(app: ApprovedApp, side: ApprovedSide = 128): DecodedPixels {
  const rgba = inflateSync(Buffer.from(APPROVED_ICON_PIXELS[app][side], "base64"));
  return { width: side, height: side, rgba };
}

/** One of ours as a picture, decoded at `side`, for an entry that draws it as it is. */
export function approvedIcon(app: ApprovedApp, side: ApprovedSide = 128): DecodedImage {
  const result = decodeAppIcon(approvedIconPixels(app, side));
  if (result.kind !== "decoded") {
    throw new Error(`the icon's pixels are refused: ${result.kind}`);
  }
  return result.image;
}

/** The file that an entry gives `<AppIcon>` for one of our apps, under `approvedIconFakes`. */
export function approvedIconFile(app: ApprovedApp): AppIconFile {
  return { folder: FOLDER, file: app, stamp: "1" };
}

/** Stands in for the reading of icons: our apps' from the set, and any other file from `others`, by
 *  its name, for an entry's made-up apps. A name in neither is an app whose icon is not read. */
export function approvedIconFakes(others: Readonly<Record<string, DecodedPixels>> = {}) {
  const pixelsOf = ({ folder, file }: AppIconFile) => folder === FOLDER ? approvedIconPixels(file as ApprovedApp) : others[file];
  const pictureOf = (icon: AppIconFile | undefined, isVeil: boolean) => {
    if (!icon) {
      return undefined;
    }
    const key = `${icon.folder}/${icon.file}/${isVeil}`;
    const pixels = decoded.has(key) ? undefined : pixelsOf(icon);
    if (pixels) {
      const result = decodeAppIcon(isVeil ? silhouette(pixels) : pixels);
      if (result.kind !== "decoded") {
        throw new Error(`the icon's pixels are refused: ${result.kind}`);
      }
      decoded.set(key, result.image);
    }
    return decoded.get(key);
  };
  return [
    fake(useAppIcon, icon => ({ image: pictureOf(icon, false) })),
    fake(useAppIconVeil, icon => ({ image: pictureOf(icon, true) })),
  ];
}
