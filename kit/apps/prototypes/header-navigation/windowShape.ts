// The window around a page's header (T545): three ways to bring the window's lights, the toolbar's
// buttons over the sidebar and the header together, after the owner (2026-12-23): "It might be a sign
// that our system doesn't work as-is and that we need to either do away with the content panel look,
// or that we need to lower the traffic lights and toolbar icons to match the header."
//   - Panel: the unified layout as it is. The content is a rounded panel 8 pt in from the window's
//     edges, and the window's bar is 44 pt, its lights and buttons centered 22 pt from the top. A
//     header taller than 28 pt has its title under that line.
//   - Lowered: the same panel, and a bar as tall as puts its lights and buttons on the header's middle.
//   - No Panel: the content reaches the window's top, end and bottom edges, a hairline between it and
//     the sidebar. The bar is as tall as the header, so everything is on one line in the middle of both.
import { barMetrics, TOOLBAR_INSET } from "@rouge-kit/components";
import type { HeaderLook } from "./headerLook.ts";

//
// Types.
//

export type WindowShape = "panel" | "lowered" | "full";

/** The measures a window takes from its shape and its header's look, in points. */
export interface WindowShapeMetrics {
  /** The window's bar: its height, and the first light's center from the window's start edge. */
  readonly bar: { readonly height: number; readonly lightCentre: number };
  /** The content's top edge, from the window's. */
  readonly inset: number;
}

/** What an app's window takes to show the header of this design round. */
export interface HeaderPreview {
  readonly look: HeaderLook;
  readonly shape: WindowShape;
}

//
// Constants.
//

export const SHAPES: readonly { readonly value: WindowShape; readonly label: string; readonly note: string }[] = [
  { value: "panel", label: "Panel", note: "As it is: the lights and the toolbar's buttons stay at the window's top, above the header's line." },
  { value: "lowered", label: "Lowered", note: "The same panel, with the lights and the toolbar's buttons brought down to the header's line." },
  { value: "full", label: "No Panel", note: "The content reaches the window's edges, and everything at the top is on one line." },
];

/** The height of the large controls a window's toolbar has (scale.ts). */
const TOOLBAR_CONTROL = 28;

//
// Functions.
//

export const shapeMetrics = (shape: WindowShape, look: HeaderLook): WindowShapeMetrics => {
  const inset = shape === "full" ? 0 : TOOLBAR_INSET;
  if (shape === "panel") {
    return { bar: barMetrics(TOOLBAR_CONTROL), inset };
  }
  // The first light stays on the corner's diagonal, as far from the start edge as from the top
  // (windowFrame.tsx).
  const height = look.height + 2 * inset;
  return { bar: { height, lightCentre: height / 2 }, inset };
};

/** The look as drawn in a shape: but for the panel, the toolbar's line is the header's middle. */
export const lookInShape = (shape: WindowShape, look: HeaderLook): HeaderLook => (shape === "panel" ? look : { ...look, line: "header" });
