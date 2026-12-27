// The looks the folder's icon is chosen from (T1907) and where their pictures are: one folder of SVGs a look.
import { dirname, join } from "node:path";
import { APPS } from "../dock/dock-apps.ts";

//
// Types.
//

export type FolderKind = "plain" | "documents" | "downloads" | "projects";

/** A shape in its colors, by its folder of pictures (draw.py makes them). */
export type Look = "front-tab" | "front-tab-colors" | "front-tab-green" | "pocket";

export type Accent = "yellow" | "blue";

//
// Constants.
//

export const KINDS: readonly FolderKind[] = ["plain", "documents", "downloads", "projects"];

/** The app icons' folder is found by dock-apps.ts; this one is beside it, in the same `kit`. */
const PICTURES = join(dirname(APPS.files.icon), "..", "..", "apps", "prototypes", "folder-icons", "icons");

//
// Functions.
//

export const folderPicture = (look: Look, kind: FolderKind) => join(PICTURES, look, `${kind}.svg`);
