// Where a window's sidebar ends: the room under its last row and the ends of its scroll bar, the
// same for the Sidebar and for a List that is one (`isInSidebar`). The rows' fade is the class
// `scroll-fade` on each one's rows (packages/style/README.md, "Scroll fade").
import { TOOLBAR_INSET, useWindowLayout } from "./window-context.ts";

//
// Constants.
//

// In the unified layout, where the bar's ends stop inside the content card's top and bottom lines
// (the owner, 2026-12-22: "Lines -2"): on the lines, the thumb looked as if it ran past the card,
// whose rounded corner leaves the card's side short of them. Measured against those lines.
const BAR_INSET = 2;
// Without the card, the bar clears the list's own rounded corner at the bottom (rounded-lg, 10
// points; kit/docs/scrolling.md, "The corner's clearance").
const CORNER_CLEAR = 4.5;

// Unified: the list runs to the pane's bottom, the fade touching it, with the toolbar inset (the
// card's mb-2) inside it as a content inset (T167, T176, T298).
const UNIFIED = { pb: TOOLBAR_INSET, bar_top: BAR_INSET, bar_bottom: TOOLBAR_INSET + BAR_INSET } as const;
// Divided: no corner at the top, and the thumb starts on the list's top edge.
const DIVIDED = { bar_top: 0, bar_bottom: CORNER_CLEAR } as const;

/** The style of a sidebar's scroller at its ends, by the layout of the window it is in. */
export function useSidebarEnds() {
  return useWindowLayout() === "unified" ? UNIFIED : DIVIDED;
}
