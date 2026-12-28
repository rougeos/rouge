// Icons that are drawn in colors, for a row or a tile that shows one: `drawnIcons.downloads`. An app says
// which one an item has; the row says how it is drawn, by its size and its selection.
import { folderSvg, type FolderKind } from "./folder-drawing.ts";

//
// Types.
//

export interface DrawnIconLook {
  /** For a tile up to `SMALL_TILE` (folder-drawing.ts). */
  readonly isSmall: boolean;
  /** On a ground in the accent: a row that is selected. */
  readonly isOnAccent: boolean;
  /** `#rrggbb`, from `useIconAccent`. */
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

const folder = (kind: FolderKind | undefined): DrawnIcon => ({
  svg: ({ accent, ...look }) => folderSvg({ kind, ...look, hasBar: false }, accent),
});

export const drawnIcons = {
  folder: folder(undefined),
  documents: folder("documents"),
  downloads: folder("downloads"),
  projects: folder("projects"),
};
