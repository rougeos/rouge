import { drawnIcons, trashIcons, type DrawnIcon } from "@rouge-kit/components";
import {
  archive, file, fileCode, fileMusic, filePlay, fileSpreadsheet, fileText, folder, image, presentation, type Icon,
} from "@rouge-kit/icons";
import { isImageName, suffix } from "./fileKinds.ts";
import type { FolderEntry } from "./folderCache.ts";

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

export function fileIcon(entry: FolderEntry): DrawnIcon {
  // The Trash's frosted version (T2884), until the owner has chosen one.
  if (entry.drawn === "trash" || entry.drawn === "fullTrash") {
    return trashIcons.frosted[entry.drawn === "trash" ? "empty" : "full"];
  }
  if (entry.drawn) {
    return drawnIcons[entry.drawn];
  }
  return drawnIcons[iconKind(entry)];
}

export function fileGlyph(entry: FolderEntry): Icon {
  return GLYPHS[iconKind(entry)];
}
