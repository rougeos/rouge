// The one focus treatment (kit/design/tokens.md, "focus-ring"): a 2 px ring in the accent at 50%
// (light and dark values in theme.css, `--color-focus-ring`), no offset, following the shape's
// corners. Every focusable component writes exactly one of these class strings in its
// template; test/style-rules.test.mjs fails on any other focus style, and test/checks.mjs
// measures the drawn ring (colour, width, offset) on every focusable control.
//
// Style templates are compiled from their literal text, so the strings are repeated in the
// templates rather than interpolated; these constants are what the rules test compares them with.

/** Controls (buttons, toggles, segments): the ring shows for keyboard focus only. A segment adds
 *  `ring-inset`, so its ring is drawn inside it and does not cover the track's edge; so does a
 *  joined button (Button.tsx, `Member`), a section's row that opens (sectionRow.tsx) and a split
 *  view's divider (splitView.tsx), so its ring does not cover its neighbour. */
export const FOCUS_RING = "focus-visible:ring-2 ring-focus-ring";

/** Text fields: the same ring, shown however focus arrived (a click too), as on classic macOS. */
export const FIELD_FOCUS_RING = "focus:ring-2 ring-focus-ring";

/** A row of a list, a table or a sidebar: the list takes the focus as a whole (marked `group`),
 *  and the ring is drawn on the row its keyboard is on, inside the row's shape, while the list
 *  has focus from the keyboard (the owner, 2026-12-16: "only on a row"). */
export const ROW_FOCUS_RING = "group-focus-visible:ring-2 ring-focus-ring ring-inset";

/** The row that an open context menu is about, when it is not a selected one: the same ring in the same
 *  shape, however the menu was asked for. No other ring is drawn meanwhile (row-menu.ts, T1670). */
export const ROW_MENU_RING = "ring-2 ring-focus-ring ring-inset";

/** An element that shows the keyboard focus by itself: no ring of its own, not even the
 *  renderer's default one, which every element that takes the focus without a look gets. A list,
 *  a table or a sidebar in the accent look, while a row is selected (selection-look.ts,
 *  selectionShowsFocus), a menu's rows, whose highlight shows it, and a document's page,
 *  whose caret shows it where there is no edge to draw a ring round (T791). Only those write it
 *  (style-rules.test.mjs). */
export const NO_FOCUS_RING = "outline-none";

/** Where a list's or a table's focus ring goes: on the keyboard's row (decided for the sidebar),
 *  or around the whole list (before; kept for the compare entry). */
export type FocusRingPlacement = "row" | "list";
