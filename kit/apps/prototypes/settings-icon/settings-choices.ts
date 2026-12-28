// The icons Settings' is chosen from (T2310): where each picture is, and the colors its figures are
// worked out from (the middle of the tile, and of the sign's face).
import { dirname, join } from "node:path";
import { t, type Text } from "@rouge-kit/intl";
import { APPS, type AppId } from "../dock/dock-apps.ts";

//
// Types.
//

export type OptionId = "gear" | "white" | "gray" | "faders" | "monitor";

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

export const OPTION_IDS: readonly OptionId[] = ["gear", "white", "gray", "faders", "monitor"];

export const OPTIONS: Record<OptionId, SettingsIcon> = {
  gear: { name: t`1 Petrol gear`, picture: picture("gear"), tile: "#2a92a5", sign: "#f6fafb" },
  white: { name: t`2 Dark gear on white`, picture: picture("white"), tile: "#f4f7fb", sign: "#4b5058" },
  gray: { name: t`3 Deeper gray`, picture: picture("gray"), tile: "#848d98", sign: "#f9f9fa" },
  faders: { name: t`4 Faders`, picture: picture("faders"), tile: "#c359bd", sign: "#fdf8fc" },
  monitor: { name: t`5 Screen`, picture: picture("monitor"), tile: "#e5557b", sign: "#fff7f8" },
};

/** The dark tiles as they are, and with a thin lighter edge. */
export const DARK_TILES: readonly AppId[] = ["browser", "terminal", "agents"];
export const withEdge = (id: AppId) => picture(`${id}-edge`);
