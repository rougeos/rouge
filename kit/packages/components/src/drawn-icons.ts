// Icons that are drawn in colors, for a row or a tile that shows one: `drawnIcons.downloads`. An app says
// which one an item has; the row says how it is drawn, by its size and its selection.
import type { Icon as IconData } from "@rouge-kit/icons";
import { fileSvg, type FileKind } from "./file-drawing.ts";
import { folderSvg, type FolderKind } from "./folder-drawing.ts";
import { trashSvg, type TrashFront } from "./trash-drawing.ts";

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
  /** The account's own folders, in Home (T2985). */
  files: folder("files"),
  apps: folder("apps"),
  config: folder("config"),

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
  files: folder("files", true),
  apps: folder("apps", true),
  config: folder("config", true),
};

const trash = (front: TrashFront, isFull: boolean, isOpen: boolean): DrawnIcon => ({
  svg: ({ isSmall }) => trashSvg({ front, isFull, isOpen, isSmall }),
});

const trashOf = (front: TrashFront) => ({
  empty: trash(front, false, false),
  emptyOpen: trash(front, false, true),
  full: trash(front, true, false),
  fullOpen: trash(front, true, true),
});

/** The Trash in each state, for `TrashIcon`. */
export const trashIcons: Readonly<Record<TrashFront, ReturnType<typeof trashOf>>> = {
  frosted: trashOf("frosted"),
  grooved: trashOf("grooved"),
};

//
// Functions.
//

/** Whether a row's icon is a drawing, or a sign in one ink. */
export function isDrawnIcon(icon: IconData | DrawnIcon): icon is DrawnIcon {
  return "svg" in icon;
}
