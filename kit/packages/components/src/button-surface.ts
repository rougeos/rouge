// How a button stands on a translucent material (T185).
import { createContext } from "react";

/** How a button stands on a translucent material (T185, a trial shown in "Buttons on a material:
 *  solid and raised (try)"): `today`, the translucent fills; `solid`, an opaque fill, white in
 *  light (the segmented control's selected segment, surface-1) and in dark the selected
 *  segment's fill made opaque (#6a6a6a: fill-4 over the track's fill-2 over the window tone), pressed, open and on one rung darker (light) or lighter (dark), opaque
 *  too, and the icon or label in the primary ink; `raised`, the same with the selected segment's shadow and edge (shadow-xs). It applies to
 *  the base and light buttons, icon buttons filled or bare, and joined buttons; the accent,
 *  primary and danger variants keep their look. Only that entry sets it.
 *
 *  The second round (2026-12-22) keeps `raised` in light for three candidates that differ only in
 *  dark, none with the dark outline of shadow-xs: `macos`, a translucent white fill (25%, AppKit's
 *  control surface in dark) that brightens when pressed, with a faint light top edge and a soft
 *  shadow; `lifted`, the raised opaque fill with its lift but no outline, and a light top edge;
 *  `quiet`, a translucent white fill (fill-3) with no edge and no shadow. */
export type ButtonSurface = "today" | "solid" | "raised" | "macos" | "lifted" | "quiet";
export const ButtonSurfaceContext = createContext<ButtonSurface>("today");

/** Whether a surface is drawn raised in light (every one but `today` and `solid`). */
export function isRaisedSurface(surface: ButtonSurface): boolean {
  return surface !== "today" && surface !== "solid";
}
