// The bar as its display makes it (T555): 28 pt tall on a plain one. On a display with a camera housing,
// which cuts into the middle of its top edge, the bar is as tall as the housing, and nothing in the
// bar is drawn behind it. How the menus and the status go around it is T606's.

import { createContext } from "react";

/** The bar on one display. */
export interface BarShape {
  /** Its height, in points. */
  readonly height: number;
  /** The width of the camera housing in the middle of the bar, in points; undefined without one. */
  readonly housing: number | undefined;
}

export const PLAIN_BAR: BarShape = { height: 28, housing: undefined };

/** The height of the bar an item stands in, which is what it takes a press over (T2768). */
export const BarHeightContext = createContext(PLAIN_BAR.height);
