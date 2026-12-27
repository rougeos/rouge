// The bar as its display makes it (T555): 28 pt tall on a plain one. On a display with a camera housing,
// which cuts into the middle of its top edge, the bar is as tall as the housing, and nothing in the
// bar is drawn behind it. How the menus and the status go around it is T606's.

/** The bar on one display. */
export interface BarShape {
  /** Its height, in points. */
  readonly height: number;
  /** The width of the camera housing in the middle of the bar, in points; undefined without one. */
  readonly housing: number | undefined;
}

export const PLAIN_BAR: BarShape = { height: 28, housing: undefined };
