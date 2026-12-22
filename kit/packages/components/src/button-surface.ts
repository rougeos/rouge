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
 *  The second round (2026-12-22): the owner chose `macos` for dark ("I like the A style for dark
 *  mode"): a translucent white fill (25%, AppKit's control surface in dark) that brightens when
 *  pressed, with a faint light top edge and a soft shadow, and no dark ring. In light, `macos` is
 *  the raised white; over the opaque chrome a real window draws until the compositor blurs (T061)
 *  white does not stand out ("we'll need to tweak the shade of the solid background until
 *  transparency lands"), so `macosShade1` to `macosShade3` try three opaque grays with a 3D edge
 *  (a white top edge and a short shadow). The segmented control follows in the same look. */
export type ButtonSurface = "today" | "solid" | "raised" | "macos" | "macosShade1" | "macosShade2" | "macosShade3";
export const ButtonSurfaceContext = createContext<ButtonSurface>("today");

/** Whether a surface is drawn raised in light (every one but `today` and `solid`). */
export function isRaisedSurface(surface: ButtonSurface): boolean {
  return surface !== "today" && surface !== "solid";
}

/** Whether a surface takes the dark look the owner chose (A: translucent white, a light top edge,
 *  no ring). */
export function isMacosSurface(surface: ButtonSurface): boolean {
  return surface === "macos" || surface === "macosShade1" || surface === "macosShade2" || surface === "macosShade3";
}

/** The light shade a surface tries on the opaque chrome, if any. */
export function lightShadeOf(surface: ButtonSurface): "shade1" | "shade2" | "shade3" | "none" {
  return surface === "macosShade1" ? "shade1" : surface === "macosShade2" ? "shade2" : surface === "macosShade3" ? "shade3" : "none";
}
