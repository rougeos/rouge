// What the dock's design round compares (T780): at most two ways for each question, the first one
// the agent's pick. The canvas's switches (dockControls.tsx) set them.
import { t, type Text } from "@rouge-kit/intl";
import type { WallpaperId } from "../materials/wallpaper-tint.ts";

//
// Types.
//

export type DockSize = "regular" | "small";
export type DockPresence = "shown" | "hides";
/** What a press on the icon of the app already in front does. */
export type SecondPress = "nothing" | "minimizes";
/** The mark under a running app: a dot, or a dot that is longer for the app in front. */
export type RunningMark = "dot" | "longer";
/** Where a minimized window goes: a small picture of it beside the folders, or its app's icon. */
export type MinimizedPlace = "beside" | "icon";
export type FolderLayout = "grid" | "list";
export type DockTint = "tinted" | "plain";

export interface DockChoices {
  readonly size: DockSize;
  readonly presence: DockPresence;
  readonly secondPress: SecondPress;
  readonly mark: RunningMark;
  readonly minimized: MinimizedPlace;
  readonly folder: FolderLayout;
  readonly tint: DockTint;
  readonly wallpaper: WallpaperId;
}

interface Option<V extends string> {
  readonly value: V;
  readonly label: Text;
}

//
// Constants.
//

export const FIRST_CHOICES: DockChoices = {
  size: "regular", presence: "shown", secondPress: "nothing", mark: "dot", minimized: "beside", folder: "grid", tint: "tinted", wallpaper: "warm",
};

export const SIZES: Option<DockSize>[] = [{ value: "regular", label: t`48 pt` }, { value: "small", label: t`40 pt` }];
export const PRESENCES: Option<DockPresence>[] = [{ value: "shown", label: t`Always there` }, { value: "hides", label: t`Hides` }];
export const SECOND_PRESSES: Option<SecondPress>[] = [{ value: "nothing", label: t`Nothing` }, { value: "minimizes", label: t`Minimizes` }];
export const MARKS: Option<RunningMark>[] = [{ value: "dot", label: t`Dot` }, { value: "longer", label: t`Longer in front` }];
export const MINIMIZED_PLACES: Option<MinimizedPlace>[] = [{ value: "beside", label: t`Its own picture` }, { value: "icon", label: t`Its app's icon` }];
export const FOLDER_LAYOUTS: Option<FolderLayout>[] = [{ value: "grid", label: t`Grid` }, { value: "list", label: t`List` }];
export const TINTS: Option<DockTint>[] = [{ value: "tinted", label: t`As windows` }, { value: "plain", label: t`None` }];
