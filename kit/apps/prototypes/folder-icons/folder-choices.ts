// What the folder's icon is chosen from (T1907): how a folder is marked, where a download's bar goes,
// and the accents it is seen in.
import type { Text } from "@rouge-kit/intl";
import { t } from "@rouge-kit/intl";
import type { FolderKind } from "./folder-drawing.ts";

//
// Types.
//

export type AccentId = "yellow" | "orange" | "red" | "pink" | "violet" | "blue" | "teal" | "green" | "slate";

/** An accent's value in light and in dark, as the theme has it for the yellow. */
export interface Accent {
  readonly name: Text;
  readonly l: string;
  readonly d: string;
}

//
// Constants.
//

export const KINDS: readonly FolderKind[] = ["plain", "documents", "downloads", "projects"];

/** The yellow is the theme's. The others only try the rule on other hues: which accents a person is
 *  offered is not settled (T1530). They are from the same scale as the yellow, at the same two steps. */
export const ACCENTS: Record<AccentId, Accent> = {
  yellow: { name: t`Yellow`, l: "#f0b100", d: "#d08700" },
  orange: { name: t`Orange`, l: "#ff6900", d: "#f54900" },
  red: { name: t`Red`, l: "#fb2c36", d: "#e7000b" },
  pink: { name: t`Pink`, l: "#f6339a", d: "#e60076" },
  violet: { name: t`Violet`, l: "#8e51ff", d: "#7f22fe" },
  blue: { name: t`Blue`, l: "#2b7fff", d: "#155dfc" },
  teal: { name: t`Teal`, l: "#00bba7", d: "#009689" },
  green: { name: t`Green`, l: "#00c950", d: "#00a63e" },
  slate: { name: t`Slate`, l: "#62748e", d: "#45556c" },
};

export const ACCENT_IDS = Object.keys(ACCENTS) as readonly AccentId[];
