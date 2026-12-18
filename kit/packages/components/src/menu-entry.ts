// What a menu lists, and the sizes and timings every menu shares (menuList.tsx has the behaviour
// they come from).
import type { Icon as IconData } from "@rouge-kit/icons";
import type { ControlSize } from "./scale.ts";

/** One line of a menu: an item, a separator or a group's label. An item with `submenu` opens it. */
export type MenuEntry =
  | {
    readonly value: string;
    readonly label: string;
    readonly icon?: IconData;
    readonly shortcut?: string;
    readonly isDisabled?: boolean;
    readonly isChecked?: boolean;
    readonly isDestructive?: boolean;
    readonly submenu?: MenuEntry[];
  }
  | { readonly separator: true }
  | { readonly group: string };

export type MenuItem = Extract<MenuEntry, { value: string }>;
export const isMenuItem = (e: MenuEntry): e is MenuItem => "value" in e;

/** The size of every menu's rows, from the control scale (scale.ts): a row is as tall as a
 *  control of that size and has its text (regular: 24 pt, 13 / 18). One size for every menu,
 *  context menu, submenu and menu bar menu (the owner, 2026-12-18, T125). */
export const MENU_SIZE: ControlSize = "regular";

/** An item's submenu opens this long after the item is highlighted (AppKit: 207 to 215 ms). */
export const SUBMENU_OPEN_MS = 200;
/** On the way to an open submenu, a pointer that stops over another item hands it the highlight
 *  after this long (AppKit: 420 to 500 ms, measured). */
export const SUBMENU_GRACE_MS = 450;
/** How far the pointer moves from the triangle's apex before the move is judged (points). */
export const APEX_STEP = 4;
/** The space between a menu's edge and its submenu's: the theme's --menu-submenu-gap. AppKit lays
 *  a submenu 5 pt over its menu (measured); the owner asked for a point between them (T125). */
export const SUBMENU_GAP = 1;
