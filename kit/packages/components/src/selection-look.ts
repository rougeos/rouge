// How a selected row is drawn in a list, a table and a sidebar (T127), and a context by which a
// screen (the canvas's comparisons) sets it for every list or every sidebar inside it, over each
// component's own `look`. Nothing sets it by default, so each component keeps its own look:
// `accent` for a list and a table, `fill` for a sidebar. (The owner, 2026-12-23: "Yes for accent.
// But only when that panel has focus (it acts like the focus ring on other controls).")
//
// - `fill`: a neutral fill, focused or not.
// - `accent`: the accent while the list has the focus, the neutral fill otherwise (AppKit's
//   focused list). Its ink is the theme's `accent-ink`, the one that reads on the accent
//   (design/accent.md): white on a deep accent, near-black on a light one (white on the default
//   yellow would be 1.9:1, below what text needs).
// - `tint`: a soft tint of the accent under the ordinary text, focused or not.
// In an inactive window every look falls back to the neutral fill, as AppKit's does.
import { createContext, useContext } from "react";

export type SelectionLook = "fill" | "accent" | "tint";

export interface SelectionLooks {
  /** Lists and tables. */
  list?: SelectionLook;
  /** Sidebars (source lists): AppKit's is a neutral fill, so they are set apart. */
  sidebar?: SelectionLook;
  /** Previews only: draw every list, table and sidebar inside as if it had the focus. */
  focus?: boolean;
  /** Previews only (T1973, to be chosen): the number of a list's count in the accent's ink, not
   *  white. */
  countInAccentInk?: boolean;
}

export const SelectionLookContext = createContext<SelectionLooks>({});

/** Set by what draws a row selected in the accent around the controls it holds: a checked box or
 *  radio button there draws a thin inner edge, or it half vanishes into the row (T1870). No list or
 *  table of ours holds a control in a row; a row that an app draws itself provides it. */
export const OnAccent = createContext(false);
export const useOnAccent = () => useContext(OnAccent);

/** The look a list or sidebar draws: the context's, if set, over its own. */
export function useSelectionLook(own: SelectionLook, kind: "list" | "sidebar"): SelectionLook {
  return useContext(SelectionLookContext)[kind] ?? own;
}

/** Previews only: whether the context draws lists as focused. */
export function useFocusPreview(): boolean {
  return !!useContext(SelectionLookContext).focus;
}

/** The ink of a selected row's secondary text and icons: none (their own), the accent's ink (on
 *  the accent), or the primary text color (on the tint, so that they read at 4.5:1 there). */
export type RowInk = "none" | "contrast" | "primary";
export const ROW_INKS = ["none", "contrast", "primary"] as const;

/** Which family of selected-row styles a row takes: f (fill), a (accent), t (tint). */
export function selectionFamily(look: SelectionLook, focused: boolean): "f" | "a" | "t" {
  if (look === "tint") return "t";
  if (focused && look === "accent") return "a";
  return "f";
}

/** Whether a selected row shows the keyboard focus by itself: the accent look turns it to the
 *  accent while the list has the focus. Such a list draws no focus ring on a selected row, nor
 *  around itself while a row is selected (the owner, 2026-12-18: "For item lists that have a very
 *  clear keyboard focus state already (the item selection becomes accent when focused) we don't
 *  need the list to have an outline on keyboard focus."). The fill and the tint look the same with
 *  and without the focus, so there the ring stays: it is the only sign. With no row selected
 *  nothing shows the focus, so the list keeps the ring around itself it has then (focus.ts,
 *  NO_FOCUS_RING is not set). */
export function selectionShowsFocus(look: SelectionLook): boolean {
  return look === "accent";
}

export function rowInk(family: "f" | "a" | "t"): RowInk {
  return family === "a" ? "contrast" : family === "t" ? "primary" : "none";
}
