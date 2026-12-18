// How a button stands on a translucent material (T185).
import { createContext } from "react";

/** How a button stands on a translucent material (T185, a trial shown in "Buttons on a material:
 *  solid and raised (try)"): `today`, the translucent fills; `solid`, an opaque fill, white in
 *  light (the segmented control's selected segment, surface-1) and in dark the selected
 *  segment's fill made opaque (#6a6a6a: fill-4 over the track's fill-2 over the window tone), pressed, open and on one rung darker (light) or lighter (dark), opaque
 *  too, and the icon or label in the primary ink; `raised`, the same with the selected segment's shadow and edge (shadow-xs). It applies to
 *  the base and light buttons, icon buttons filled or bare, and joined buttons; the accent,
 *  primary and danger variants keep their look. Only that entry sets it. */
export type ButtonSurface = "today" | "solid" | "raised";
export const ButtonSurfaceContext = createContext<ButtonSurface>("today");
