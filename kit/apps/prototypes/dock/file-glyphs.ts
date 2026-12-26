// The glyph of each kind of file in a pinned folder (T780): large in its grid, small in its menu.
import { fileArchive, fileImage, fileMusic, fileSpreadsheet, fileText, fileVideo, type Icon } from "@rouge-kit/icons";
import type { FileKind } from "./dock-apps.ts";

export const FILE_GLYPHS: Record<FileKind, Icon> = { image: fileImage, document: fileText, sheet: fileSpreadsheet, archive: fileArchive, audio: fileMusic, video: fileVideo };
