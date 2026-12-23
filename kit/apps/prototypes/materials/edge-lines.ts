// The window's double edge, tried in light (T612, iteration 2; the owner, 2026-12-23: "in dark mode
// there's what looks like a double border, light and dark. I like that effect. Can we try having
// the same effect in light mode?"). For the canvas only: the library's frame is not changed.
//
// In dark the two lines are the theme's: a black line 1 pt wide just outside the window (the first
// layer of `shadow-window`, 90%) and a white line 0.5 pt wide just inside it (the frame's ring,
// `line-2`, 20%). In light the outside line is transparent today, and the inside one is black at
// 20%, so there is one line. The double edge in light has the same two lines at the same places:
// dark outside, light inside.

//
// Types.
//

/** The window's edge in light: today's one line, or the two lines. Dark is the same in both. */
export type EdgeLook = "today" | "double";

//
// Constants.
//

/** The line just outside the window, in light: its width in points and its color. */
export const OUTSIDE = { width: 1, color: "#00000038" } as const;
/** The line just inside the window, in light. */
export const INSIDE = { width: 0.5, color: "#ffffffe6" } as const;
// The inside line in dark, as the frame's own ring has it (`line-2`): the ring below replaces it.
const INSIDE_DARK = "#ffffff33";

//
// Styles.
//

/** What the edge adds to the frame's style: nothing today; the inside line, in the ring's place. */
export function insideLine(edge: EdgeLook): Record<string, unknown> {
  return edge === "double" ? { ring: [INSIDE.width, 0, { l: INSIDE.color, d: INSIDE_DARK }] } : {};
}

/** The style of the box under the window that casts the outside line, in light only: in dark the
 *  window's shadow has its own. */
export const OUTSIDE_LINE = { shadow: [[0, 0, 0, OUTSIDE.width, { l: OUTSIDE.color, d: "#00000000" }]] };
