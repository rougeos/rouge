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

export interface DockChoices {
  readonly size: DockSize;
  readonly presence: DockPresence;
  readonly folder: FolderLayout;
  readonly wallpaper: WallpaperId;
}

interface Option<V extends string> {
  readonly value: V;
  readonly label: Text;
}

//
// Constants.
//

export const FIRST_CHOICES: DockChoices = { size: "regular", presence: "shown", folder: "grid", wallpaper: "warm" };

export const SIZES: Option<DockSize>[] = [{ value: "regular", label: t`48 pt` }, { value: "small", label: t`40 pt` }];
export const PRESENCES: Option<DockPresence>[] = [{ value: "shown", label: t`Always There` }, { value: "hides", label: t`Hides Automatically` }];
export const FOLDER_LAYOUTS: Option<FolderLayout>[] = [{ value: "grid", label: t`Grid` }, { value: "list", label: t`List` }];
