// What a person sets for the dock (T780), and the wallpaper it is judged on. The switches above the
// screen (dockControls.tsx) set them; whether it hides and how a folder opens are in the dock's own
// menus too.
import { t, type Text } from "@rouge-kit/intl";
import type { WallpaperId } from "../materials/wallpaper-tint.ts";

//
// Types.
//

export type DockSize = "regular" | "small";
export type DockPresence = "shown" | "hides";
export type FolderLayout = "grid" | "list";
/** From the folder card's edges to its title and its button, in points. */
export type CardEdge = "10" | "12" | "14";

export interface DockChoices {
  readonly size: DockSize;
  readonly presence: DockPresence;
  readonly folder: FolderLayout;
  readonly cardEdge: CardEdge;
  readonly wallpaper: WallpaperId;
}

interface Option<V extends string> {
  readonly value: V;
  readonly label: Text;
}

//
// Constants.
//

export const FIRST_CHOICES: DockChoices = { size: "regular", presence: "shown", folder: "grid", cardEdge: "12", wallpaper: "warm" };

export const SIZES: Option<DockSize>[] = [{ value: "regular", label: t`48 pt` }, { value: "small", label: t`40 pt` }];
export const PRESENCES: Option<DockPresence>[] = [{ value: "shown", label: t`Always There` }, { value: "hides", label: t`Hides Automatically` }];
export const FOLDER_LAYOUTS: Option<FolderLayout>[] = [{ value: "grid", label: t`Grid` }, { value: "list", label: t`List` }];
export const CARD_EDGES: Option<CardEdge>[] = [{ value: "10", label: t`10 pt` }, { value: "12", label: t`12 pt` }, { value: "14", label: t`14 pt` }];
