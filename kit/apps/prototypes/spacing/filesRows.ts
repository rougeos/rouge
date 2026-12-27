// A folder as Files lists it, for the spacing review (T454): its icons, their inks and its columns
// (apps/files/src/filesTable.tsx, and the details of T1133), with the five pictures of its own
// canvas entry (T775), painted in code at the size a list asks for.
import { archive, fileText, folder, image, type Icon } from "@rouge-kit/icons";
import { decodedImage, type DecodedImage } from "@rouge-kit/react";

//
// Types.
//

export interface FilesRow {
  readonly name: string;
  readonly icon: Icon;
  readonly isFolder: boolean;
  readonly modified: string;
  readonly size: string;
  readonly kind: string;
  readonly picture?: DecodedImage;
}

interface Scene {
  readonly width: number;
  readonly height: number;
  readonly sky: number;
  readonly haze: number;
  readonly hill: number;
  readonly water: number;
}

//
// Pictures.
//

const SCENES: readonly Scene[] = [
  { width: 32, height: 22, sky: 0x217fba, haze: 0xc9f4eb, hill: 0x16686b, water: 0x42b5bf },
  { width: 32, height: 20, sky: 0x844776, haze: 0xffbd62, hill: 0x472544, water: 0xd85953 },
  { width: 22, height: 32, sky: 0x72acaa, haze: 0xf1e0a5, hill: 0x193e31, water: 0x86a35e },
  { width: 32, height: 32, sky: 0x1c154c, haze: 0x8183df, hill: 0x181a3d, water: 0x363d8a },
  { width: 32, height: 14, sky: 0xe2533a, haze: 0xffe578, hill: 0x61213e, water: 0xfa824b },
];

function paint(index: number): DecodedImage | undefined {
  const { width, height, sky, haze, hill, water } = SCENES[index]!;
  const rgba = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const u = x / width;
      const v = y / height;
      const ridge = 0.48 + 0.11 * Math.cos(8 * u + index) + 0.06 * Math.sin(15 * u - index);
      const isSun = Math.hypot(x - width * (index % 2 ? 0.3 : 0.7), y - 0.29 * height) < height * 0.135;
      const isShore = Math.abs(u - 0.5) > 0.47 - (v - 0.67) * 0.6;
      const color = v > 0.64 ? (isShore ? hill : water) : v > ridge ? hill : isSun ? 0xfff9da : sky;
      const blend = color === sky ? v * 1.55 : 0;
      const at = (y * width + x) * 4;
      for (let channel = 0; channel < 3; channel++) {
        const shift = 16 - 8 * channel;
        rgba[at + channel] = ((color >> shift) & 255) * (1 - blend) + ((haze >> shift) & 255) * blend;
      }
      rgba[at + 3] = 255;
    }
  }
  const made = decodedImage({ width, height, rgba });
  return made.kind === "decoded" ? made.image : undefined;
}

//
// Rows.
//

const folderRow = (name: string, modified: string): FilesRow => ({ name, icon: folder, isFolder: true, modified, size: "—", kind: "Folder" });
const fileRow = (name: string, icon: Icon, modified: string, size: string, kind: string): FilesRow => ({ name, icon, isFolder: false, modified, size, kind });
const pictureRow = (name: string, index: number, modified: string, size: string, kind: string): FilesRow =>
  ({ ...fileRow(name, image, modified, size, kind), picture: paint(index) });

/** Folders first and then by name, as Files sorts them. */
export const FILES_ROWS: readonly FilesRow[] = [
  folderRow("Documents", "Dec 24, 9:41 AM"),
  folderRow("Projects", "Dec 23, 6:12 PM"),
  pictureRow("Alpine lake.jpg", 0, "Aug 14, 3:20 PM", "2.4 MB", "JPEG"),
  fileRow("Book list.txt", fileText, "Nov 2, 11:05 AM", "4 kB", "Text"),
  pictureRow("Coast at dusk.jpg", 1, "Sep 6, 8:47 PM", "3.1 MB", "JPEG"),
  pictureRow("Forest trail.jpg", 2, "Oct 11, 2:15 PM", "1.8 MB", "JPEG"),
  fileRow("Garden plan.pdf", fileText, "Mar 30, 10:30 AM", "640 kB", "PDF"),
  pictureRow("Moonrise.png", 3, "Dec 4, 5:58 PM", "5.6 MB", "PNG"),
  fileRow("Recordings.zip", archive, "Dec 20, 4:02 PM", "88 MB", "Archive"),
  pictureRow("Sunrise panorama.jpg", 4, "Jul 1, 5:36 AM", "9.2 MB", "JPEG"),
];

export const FILES_SELECTED = "Coast at dusk.jpg";

/** The columns after the name, in points: a date, a size, a kind. */
export const FILES_WIDTHS = { modified: 123, size: 79, kind: 82 };
