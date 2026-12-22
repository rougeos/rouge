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
 *  the raised white with a 3D edge (a faint hairline, heavier at the bottom, and a soft lift) in place
 *  of shadow-xs;
 *  over the opaque chrome it stands out on a gray chrome, not a white one ("changing the solid
 *  shade of the window background so that we can keep on using white buttons"). The segmented
 *  control follows in the same look. */
export type ButtonSurface = "today" | "solid" | "raised" | "macos";
export const ButtonSurfaceContext = createContext<ButtonSurface>("today");

/** Whether a surface is drawn raised in light (every one but `today` and `solid`). */
export function isRaisedSurface(surface: ButtonSurface): boolean {
  return surface !== "today" && surface !== "solid";
}

/** Whether a surface takes the look the owner chose (A: in dark a translucent white, a light top
 *  edge, no ring; in light white with a 3D edge). */
export function isMacosSurface(surface: ButtonSurface): boolean {
  return surface === "macos";
}
