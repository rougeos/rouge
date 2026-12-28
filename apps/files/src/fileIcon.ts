import {
  archive, file, fileCode, fileMusic, filePlay, fileSpreadsheet, fileText, image, presentation,
  type FilledIcon, type Icon,
} from "@rouge-kit/icons";
import type { Glyph } from "@rouge-kit/react";
import { isImageName, suffix } from "./fileKinds.ts";
import type { FolderEntry } from "./folderCache.ts";

// The Line folder (T1128, T775). Each size has its own tab, corners and ink width.
const FOLDERS = {
  16: {
    name: "folder", v: 16, o: "",
    f: "M1 4A2 2 0 0 1 3 2L6 2A2 2 0 0 1 7.414 2.586L8.243 3.414A2 2 0 0 0 9.657 4L13 4A2 2 0 0 1 15 6L15 12A2 2 0 0 1 13 14L3 14A2 2 0 0 1 1 12ZM2 6.268A2 2 0 0 1 3 6L13 6A2 2 0 0 1 14 6.268L14 6A1 1 0 0 0 13 5L9.657 5A3 3 0 0 1 7.536 4.121L6.707 3.293A1 1 0 0 0 6 3L3 3A1 1 0 0 0 2 4ZM2 12A1 1 0 0 0 3 13L13 13A1 1 0 0 0 14 12L14 8A1 1 0 0 0 13 7L3 7A1 1 0 0 0 2 8Z",
    faint: "M2 4A1 1 0 0 1 3 3L6 3A1 1 0 0 1 6.707 3.293L7.536 4.121A3 3 0 0 0 9.657 5L13 5A1 1 0 0 1 14 6L14 6.268A2 2 0 0 0 13 6L3 6A2 2 0 0 0 2 6.268ZM2 8A1 1 0 0 1 3 7L13 7A1 1 0 0 1 14 8L14 12A1 1 0 0 1 13 13L3 13A1 1 0 0 1 2 12Z",
  },
  64: {
    name: "folder", v: 64, o: "",
    f: "M4 16A6 6 0 0 1 10 10L24 10A6 6 0 0 1 28.243 11.758L32.728 16.243A6 6 0 0 0 36.971 18L54 18A6 6 0 0 1 60 24L60 48A6 6 0 0 1 54 54L10 54A6 6 0 0 1 4 48ZM6 26.528A6 6 0 0 1 10 25L54 25A6 6 0 0 1 58 26.528L58 24A4 4 0 0 0 54 20L36.971 20A8 8 0 0 1 31.314 17.657L26.828 13.172A4 4 0 0 0 24 12L10 12A4 4 0 0 0 6 16ZM6 48A4 4 0 0 0 10 52L54 52A4 4 0 0 0 58 48L58 31A4 4 0 0 0 54 27L10 27A4 4 0 0 0 6 31Z",
    faint: "M6 16A4 4 0 0 1 10 12L24 12A4 4 0 0 1 26.828 13.172L31.314 17.657A8 8 0 0 0 36.971 20L54 20A4 4 0 0 1 58 24L58 26.528A6 6 0 0 0 54 25L10 25A6 6 0 0 0 6 26.528ZM6 31A4 4 0 0 1 10 27L54 27A4 4 0 0 1 58 31L58 48A4 4 0 0 1 54 52L10 52A4 4 0 0 1 6 48Z",
  },
  96: {
    name: "folder", v: 96, o: "",
    f: "M6 23A9 9 0 0 1 15 14L37 14A9 9 0 0 1 43.364 16.637L50.092 23.364A9 9 0 0 0 56.456 26L81 26A9 9 0 0 1 90 35L90 73A9 9 0 0 1 81 82L15 82A9 9 0 0 1 6 73ZM9 38.292A9 9 0 0 1 15 36L81 36A9 9 0 0 1 87 38.292L87 35A6 6 0 0 0 81 29L56.456 29A12 12 0 0 1 47.971 25.485L41.243 18.758A6 6 0 0 0 37 17L15 17A6 6 0 0 0 9 23ZM9 73A6 6 0 0 0 15 79L81 79A6 6 0 0 0 87 73L87 45A6 6 0 0 0 81 39L15 39A6 6 0 0 0 9 45Z",
    faint: "M9 23A6 6 0 0 1 15 17L37 17A6 6 0 0 1 41.243 18.758L47.971 25.485A12 12 0 0 0 56.456 29L81 29A6 6 0 0 1 87 35L87 38.292A9 9 0 0 0 81 36L15 36A9 9 0 0 0 9 38.292ZM9 45A6 6 0 0 1 15 39L81 39A6 6 0 0 1 87 45L87 73A6 6 0 0 1 81 79L15 79A6 6 0 0 1 9 73Z",
  },
} satisfies Record<16 | 64 | 96, FilledIcon & Glyph>;

export function fileIcon(entry: FolderEntry, size: keyof typeof FOLDERS = 16): Icon {
  if (entry.kind === "directory") {
    return FOLDERS[size];
  }
  if (entry.kind !== "file") {
    return file;
  }
  // A label may omit the suffix or end with a byte-name collision marker.
  switch (suffix(entry.name)) {
    case "zip": case "gz": case "tar":
      return archive;
    case "pdf": case "txt": case "md": case "odt": case "doc": case "docx":
      return fileText;
    case "csv": case "ods": case "xls": case "xlsx":
      return fileSpreadsheet;
    case "odp": case "ppt": case "pptx":
      return presentation;
    case "flac": case "mp3": case "m4a": case "wav": case "ogg": case "opus":
      return fileMusic;
    case "mp4": case "m4v": case "mov": case "mkv": case "webm":
      return filePlay;
    case "ts": case "tsx": case "js": case "jsx": case "mjs": case "rs": case "py": case "sh":
      return fileCode;
    default:
      return isImageName(entry.name) ? image : file;
  }
}
