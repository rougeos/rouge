// The icons Settings' is chosen from (T2310): where each picture is, and the colors its figures are
// worked out from (the middle of the tile, and of the sign's face).
import { dirname, join } from "node:path";
import { t, type Text } from "@rouge-kit/intl";
import { APPS } from "../dock/dock-apps.ts";

//
// Types.
//

export type OptionId = "edge" | "deeper" | "deepest" | "blue-gray" | "slate";

export interface SettingsIcon {
  readonly name: Text;
  readonly picture: string;
  readonly tile: string;
  readonly sign: string;
}

//
// Constants.
//

/** The app icons' folder is found by dock-apps.ts; this one is beside it, in the same `kit`. */
const PICTURES = join(dirname(APPS.files.icon), "..", "..", "apps", "prototypes", "settings-icon", "icons");
const picture = (name: string) => join(PICTURES, `${name}.svg`);

export const TODAY: SettingsIcon = { name: t`Today`, picture: APPS.settings.icon, tile: "#b3b9c1", sign: "#f9f9fa" };
export const FILES: SettingsIcon = { name: t`Files`, picture: APPS.files.icon, tile: "#377ef3", sign: "#f7f9ff" };

export const OPTION_IDS: readonly OptionId[] = ["edge", "deeper", "deepest", "blue-gray", "slate"];

/** Today's gear, as it is, on five tiles, from the smallest change to the largest. */
export const OPTIONS: Record<OptionId, SettingsIcon> = {
  edge: { name: t`1 A darker edge`, picture: picture("edge"), tile: "#b3b9c1", sign: TODAY.sign },
  deeper: { name: t`2 One step deeper`, picture: picture("deeper"), tile: "#a1a9b1", sign: TODAY.sign },
  deepest: { name: t`3 Two steps deeper`, picture: picture("deepest"), tile: "#8e96a0", sign: TODAY.sign },
  "blue-gray": { name: t`4 Blue-gray`, picture: picture("blue-gray"), tile: "#849bb2", sign: TODAY.sign },
  slate: { name: t`5 Slate blue`, picture: picture("slate"), tile: "#698db0", sign: TODAY.sign },
};
