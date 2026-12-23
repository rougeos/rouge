// The switches of T612's tinted desktop (tintDesktop.tsx): the wallpaper, where the tint comes
// from, how strong it is, which surfaces take it, whether the windows' chrome is the material or
// opaque, and the windows' edge in light. Their choices, with the names the panel shows
// (tintPanel.tsx).
import { useState } from "react";
import { t, type Text } from "@rouge-kit/intl";
import type { EdgeLook } from "./edge-lines.ts";
import type { TintChrome, TintScope, TintSource, TintStrength, WallpaperId } from "./wallpaper-tint.ts";

//
// Types.
//

export interface TintChoices {
  readonly wallpaper: WallpaperId;
  readonly source: TintSource;
  readonly strength: TintStrength;
  readonly scope: TintScope;
  readonly chrome: TintChrome;
  readonly edge: EdgeLook;
}

//
// Constants.
//

export const WALLPAPER_CHOICES: { value: WallpaperId; label: Text }[] = [
  { value: "warm", label: t`Warm` },
  { value: "cold", label: t`Cold` },
  { value: "vivid", label: t`Vivid` },
  { value: "gray", label: t`Gray` },
  { value: "night", label: t`Night` },
  { value: "bright", label: t`Bright` },
];

export const SOURCE_CHOICES: { value: TintSource; label: Text }[] = [
  { value: "none", label: t`None` },
  { value: "whole", label: t`Whole picture` },
  { value: "under", label: t`Under the window` },
];

export const STRENGTH_CHOICES: { value: TintStrength; label: Text }[] = [
  { value: "subtle", label: t`Subtle` },
  { value: "medium", label: t`Medium` },
  { value: "strong", label: t`Strong` },
];

export const SCOPE_CHOICES: { value: TintScope; label: Text }[] = [
  { value: "chrome", label: t`Chrome` },
  { value: "content", label: t`Chrome and content` },
];

export const CHROME_CHOICES: { value: TintChrome; label: Text }[] = [
  { value: "material", label: t`Material` },
  { value: "opaque", label: t`Opaque` },
];

export const EDGE_CHOICES: { value: EdgeLook; label: Text }[] = [
  { value: "today", label: t`Today` },
  { value: "black", label: t`Black, 22%` },
  { value: "gray", label: t`Gray, 60%` },
];

/** The first state. The tint is what the owner settled in the round (2026-12-23: "Ok for: Whole
 *  picture. Strong. Chrome. Material."; "Yes, double line."); the color of the edge's outside line in light is open. */
export const INITIAL_TINT: TintChoices = {
  wallpaper: "warm", source: "whole", strength: "strong", scope: "chrome", chrome: "material", edge: "black",
};

//
// Hook.
//

/** The switches, from `initial` (a scratch entry's starting point; INITIAL_TINT by default). */
export function useTintSwitches(initial: Partial<TintChoices> = {}) {
  const [choices, setChoices] = useState<TintChoices>({ ...INITIAL_TINT, ...initial });
  const set = <K extends keyof TintChoices>(key: K) => (value: TintChoices[K]) => setChoices((c) => ({ ...c, [key]: value }));
  return { choices, set };
}
export type TintSwitches = ReturnType<typeof useTintSwitches>;
