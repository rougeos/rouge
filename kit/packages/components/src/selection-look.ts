// How a selected row is drawn in a list, a table and a sidebar (T127), and a context by which a
// screen (the canvas's comparisons) sets it for every list or every sidebar inside it, over each
// component's own `look`. Nothing sets it by default, so each component keeps its own look.
//
// - `fill`: a neutral fill, focused or not.
// - `accent`: the accent while the list has the focus, the neutral fill otherwise (AppKit's
//   focused list). Its ink is the theme's `accent-ink`, the one of higher contrast on the accent
//   (accent-ink.ts): white on a deep accent, near-black on a light one (white on the default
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
}

export const SelectionLookContext = createContext<SelectionLooks>({});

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

export function rowInk(family: "f" | "a" | "t"): RowInk {
  return family === "a" ? "contrast" : family === "t" ? "primary" : "none";
}
