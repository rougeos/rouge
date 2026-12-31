// The set as it was before the change: gray signs, and on a selected row the deep tones and the edge.
import type { DrawnIcon } from "../../../packages/components/src/drawn-icons.ts";
import { fileSvg, type FileKind } from "./today-file-drawing.ts";
import { folderSvg, type FolderKind } from "./today-folder-drawing.ts";

const folder = (kind: FolderKind | undefined): DrawnIcon => ({ svg: ({ accent, ...look }) => folderSvg({ kind, ...look, hasBar: false }, accent) });
const file = (kind: FileKind | undefined): DrawnIcon => ({ svg: ({ isSmall }) => fileSvg({ kind, isSmall }) });

export const todayIcons = {
  folder: folder(undefined), documents: folder("documents"), downloads: folder("downloads"), projects: folder("projects"),
  file: file(undefined), text: file("text"), pdf: file("pdf"), image: file("image"), video: file("video"),
  audio: file("audio"), sheet: file("sheet"), slides: file("slides"), code: file("code"), archive: file("archive"),
};
