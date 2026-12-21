// T337's design round only: the numbers of a menu row's icon made live, so that the canvas's
// Dropdowns page can change them on the real rows (menuList.tsx reads them; select.tsx reads the
// inset to keep its label over the trigger's). Not exported from the package. When the owner has
// settled the values, they become the rows' own and this file goes.
import { createContext } from "react";

/** What the page has changed; a value left out is the row's own. All in points. */
export interface MenuRowTuning {
  /** The leading icon's side. */
  readonly icon?: number;
  /** From the leading icon to the label. */
  readonly gap?: number;
  /** The row's start padding: from the highlight's edge to the icon (or the label). */
  readonly inset?: number;
  /** The check column's width (the trailing slot that holds a check). */
  readonly check?: number;
  /** A row with no icon in a menu where others have one: its label lines up with theirs (true,
   *  the rows' own way), or starts where the icon would be (false). */
  readonly isLabelAligned?: boolean;
  /** One end column, shared by the check and the submenu's chevron, kept only on rows that can be
   *  checked or have a submenu, so a check and a shortcut reach the edge (the owner, 2026-12-21:
   *  "the checkmark is not all the way to the right", "shortcuts are not all the way to the
   *  right"). Today each is a column of the whole menu. */
  readonly hasOneEnd?: boolean;
  /** From the menu's edge to its submenu's (SUBMENU_GAP). */
  readonly submenuGap?: number;
  /** The submenu moved down (up, below zero) from where its first row lies on its item. */
  readonly submenuShift?: number;
}

/** The rows' own values (MENU_SIZE, regular), as menuList.tsx draws them. */
export const MENU_ROW_DEFAULTS = { icon: 14, gap: 8, inset: 10, check: 14, isLabelAligned: true, submenuGap: 1, submenuShift: 0 } as const;

export const MenuRowTuningContext = createContext<MenuRowTuning>({});
