import { drawnIcons, trashIcons, type DrawnIcon } from "@rouge-kit/components";
import {
  archive, file, fileCode, fileMusic, filePlay, fileSpreadsheet, fileText, folder, image, presentation, type Icon,
} from "@rouge-kit/icons";
import { APPS_PATH, childPath, CONFIG_PATH } from "./accountPlaces.ts";
import { isImageName, suffix } from "./fileKinds.ts";
import type { FolderEntry } from "./folderCache.ts";
import { TRASH_PATH } from "./trashPath.ts";

// The picker uses glyphs, as does Columns for a file without a preview.
const GLYPHS = {
  folder, file, archive, image, pdf: fileText, text: fileText, sheet: fileSpreadsheet,
  slides: presentation, audio: fileMusic, video: filePlay, code: fileCode,
};

function iconKind(entry: FolderEntry): keyof typeof GLYPHS {
  if (entry.kind === "directory") {
    return "folder";
  }
  if (entry.kind !== "file") {
    return "file";
  }
  return fileKind(entry.name);
}

export function fileKind(name: string) {
  // A label may omit the suffix or end with a byte-name collision marker.
  switch (suffix(name)) {
    case "zip": case "gz": case "tar":
      return "archive";
    case "pdf":
      return "pdf";
    case "txt": case "md": case "odt": case "doc": case "docx":
      return "text";
    case "csv": case "ods": case "xls": case "xlsx":
      return "sheet";
    case "odp": case "ppt": case "pptx":
      return "slides";
    case "flac": case "mp3": case "m4a": case "wav": case "ogg": case "opus":
      return "audio";
    case "mp4": case "m4v": case "mov": case "mkv": case "webm":
      return "video";
    case "ts": case "tsx": case "js": case "jsx": case "mjs": case "rs": case "py": case "sh":
      return "code";
    default:
      return isImageName(name) ? "image" : "file";
  }
}

/** The folders that have a sign, by where they are: the account's own, and the standard folders
 *  where this account has them. A folder that only has such a name is a plain one. */
export type FolderSigns = ReadonlyMap<string, DrawnIcon>;

export function folderSigns(destinations: readonly { readonly kind: "documents" | "downloads" | "projects"; readonly path: string }[]): FolderSigns {
  return new Map([
    ["", drawnIcons.files], [APPS_PATH, drawnIcons.apps], [CONFIG_PATH, drawnIcons.config],
    // Home's Trash is drawn as it is.
    [TRASH_PATH, trashIcons.empty],
    ...destinations.map(({ kind, path }) => [path, drawnIcons[kind]] as const),
  ]);
}

/** `folder` is the one the row is in. With no `signs`, as on a disk, every folder is plain. */
export function fileIcon(entry: FolderEntry, signs?: FolderSigns, folder = ""): DrawnIcon {
  if (signs && entry.kind === "directory") {
    const path = childPath(folder, entry.name);
    const sign = path === TRASH_PATH && entry.isFull ? trashIcons.full : signs.get(path);
    if (sign) {
      return sign;
    }
  }
  return drawnIcons[iconKind(entry)];
}

export function fileGlyph(entry: FolderEntry): Icon {
  return GLYPHS[iconKind(entry)];
}
