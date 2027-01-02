// Icons that are drawn in colors, for a row or a tile that shows one: `drawnIcons.downloads`. An app says
// which one an item has; the row says how it is drawn, by its size and its selection.
import type { Icon as IconData } from "@rouge-kit/icons";
import { fileSvg, type FileKind } from "./file-drawing.ts";
import { folderSvg, type FolderKind } from "./folder-drawing.ts";
import { trashSvg } from "./trash-drawing.ts";

//
// Types.
//

export interface DrawnIconLook {
  /** For a tile up to `SMALL_TILE` (folder-drawing.ts). */
  readonly isSmall: boolean;
  /** On a ground in the accent: a row that is selected. */
  readonly isOnAccent: boolean;
  /** `#rrggbb`, from `useAccent`. */
  readonly accent: string;
}

/** The same object each time for the same icon, so that a row can compare it. */
export interface DrawnIcon {
  /** Its picture as an SVG, `PICTURE` times as large as its tile (folder-drawing.ts). */
  readonly svg: (look: DrawnIconLook) => string;
}

//
// Icons.
//

const folder = (kind: FolderKind | undefined, hasBar = false): DrawnIcon => ({
  svg: ({ accent, ...look }) => folderSvg({ kind, ...look, hasBar }, accent),
});

/** The same on a row that is selected: the paper stays white there. */
const file = (kind: FileKind | undefined): DrawnIcon => ({ svg: ({ isSmall }) => fileSvg({ kind, isSmall }) });

export const drawnIcons = {
  folder: folder(undefined),
  documents: folder("documents"),
  downloads: folder("downloads"),
  projects: folder("projects"),

  /** Any file that is of none of the kinds below. */
  file: file(undefined),
  text: file("text"),
  pdf: file("pdf"),
  image: file("image"),
  video: file("video"),
  audio: file("audio"),
  sheet: file("sheet"),
  slides: file("slides"),
  code: file("code"),
  archive: file("archive"),
};

/** The folders with room for a download's bar, for `FolderIcon`. */
export const foldersWithBar: Readonly<Record<"folder" | FolderKind, DrawnIcon>> = {
  folder: drawnIcons.folder,
  documents: folder("documents", true),
  downloads: folder("downloads", true),
  projects: folder("projects", true),
};

const trash = (isBefore: boolean, isFull: boolean, isOpen: boolean): DrawnIcon => ({
  svg: ({ isSmall }) => trashSvg({ isBefore, isFull, isOpen, isSmall }),
});

const trashOf = (isBefore: boolean) => ({
  empty: trash(isBefore, false, false),
  emptyOpen: trash(isBefore, false, true),
  full: trash(isBefore, true, false),
  fullOpen: trash(isBefore, true, true),
});

/** The Trash in each state, for `TrashIcon`; `before` is how it stood before. */
export const trashIcons: Readonly<Record<"now" | "before", ReturnType<typeof trashOf>>> = { now: trashOf(false), before: trashOf(true) };

//
// Functions.
//

/** Whether a row's icon is a drawing, or a sign in one ink. */
export function isDrawnIcon(icon: IconData | DrawnIcon): icon is DrawnIcon {
  return "svg" in icon;
}
