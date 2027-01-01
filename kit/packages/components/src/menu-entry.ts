// What a menu lists, and the sizes and timings every menu shares (menuList.tsx has the behaviour
// they come from).
import type { Icon as IconData } from "@rouge-kit/icons";
import type { DrawnIcon } from "./drawn-icons.ts";
import type { ControlSize } from "./scale.ts";
import type { Text } from "@rouge-kit/intl";
import type { AppIconFile } from "@rouge-kit/system";

/** One line of a menu: an item, a separator or a group's label. An item with `submenu` opens it.
 *  An item with `isSwitchedOn` is a switch: its label heads what stands below it, a press turns it
 *  and the menu stays open. It has no icon, shortcut, check or submenu. The system's own menu
 *  (macOS) cannot draw one: there it is an item with a check, and a press closes the menu.
 *  An item with `level` is a slider across the row, of which `label` is the name alone: it is never
 *  chosen, a press or a drag on it sets the level, Left and Right move it, and the menu stays open. */
export type MenuEntry =
  | {
    readonly value: string;
    readonly label: Text;
    /** A sign, or one drawn in colors (`drawnIcons`), which the system's own menu draws none of. */
    readonly icon?: IconData | DrawnIcon;
    /** For an item that is an app: its icon, in the icon's place (`AppIcon`), `file` undefined for an
     *  app with none. The system's own menu draws none. */
    readonly app?: { readonly file: AppIconFile | undefined };
    readonly shortcut?: string;
    /** A few faint words or a figure at the row's end, of what the row names: "Connecting…", "70%". A
     *  switch has none, and the system's own menu (macOS) does not draw it. */
    readonly detail?: Text;
    /** What assistive technology says after the label, in place of `detail`: what stands beside the item
     *  and one chooses by, as a warning above it. Not drawn. */
    readonly description?: Text;
    /** With `isDisabled`: a line that warns, or that says what is so (the Wi-Fi menu's connection by
     *  cable). It takes no press and is drawn at the text's full strength, not faded as what cannot be
     *  used. */
    readonly isWarning?: boolean;
    readonly isDisabled?: boolean;
    readonly isChecked?: boolean;
    readonly isSwitchedOn?: boolean;
    /** From 0 to 1. Its `onLevel` is told each level it is moved to. The system's own menu (macOS)
     *  cannot draw one and leaves the row out. */
    readonly level?: number;
    readonly onLevel?: (level: number) => void;
    readonly isDestructive?: boolean;
    /** Shown and chosen in this item's place while Option is held, as on a Mac: Quit, Force Quit. The
     *  row is as wide as the wider of the two. Not for a switch, a slider or an item with a submenu,
     *  and the system's own menu (macOS) does not draw it. */
    readonly alternate?: { readonly value: string; readonly label: Text; readonly isDestructive?: boolean };
    readonly submenu?: MenuEntry[];
  }
  | { readonly separator: true }
  | { readonly group: string };

export type MenuItem = Extract<MenuEntry, { value: string }>;
export const isMenuItem = (e: MenuEntry): e is MenuItem => "value" in e;

/** The heading each row stands under, by the row's value (T1912): a section ends at the next heading
 *  or at a separator, and a row in none has no heading. */
export function headingsOf(entries: readonly MenuEntry[]): ReadonlyMap<string, string> {
  const headings = new Map<string, string>();
  let heading: string | undefined;
  for (const e of entries) {
    if ("group" in e) heading = e.group;
    else if ("separator" in e) heading = undefined;
    else if (heading !== undefined) headings.set(e.value, heading);
  }
  return headings;
}

/** The size of every menu's rows, from the control scale (scale.ts): a row is as tall as a
 *  control of that size and has its text (regular: 24 pt, 13 / 18). One size for every menu,
 *  context menu, submenu and menu bar menu (the owner, 2026-12-18, T125). */
export const MENU_SIZE: ControlSize = "regular";

/** How fast a menu longer than its room scrolls while the pointer rests at an end of it, in points
 *  a second: about seventeen rows, quick enough to cross a long list and slow enough to stop on a
 *  name. */
export const SCROLL_SPEED = 400;

/** An item's submenu opens this long after the item is highlighted (AppKit: 207 to 215 ms). */
export const SUBMENU_OPEN_MS = 200;
/** On the way to an open submenu, a pointer that stops over another item hands it the highlight
 *  after this long (AppKit: 420 to 500 ms, measured). */
export const SUBMENU_GRACE_MS = 450;
/** How far the pointer moves from the triangle's apex before the move is judged (points). */
export const APEX_STEP = 4;
/** From a menu's edge to its submenu's: the theme's --menu-submenu-gap; below zero, the submenu
 *  lies over the menu. AppKit lays a submenu 5 pt over its menu (measured). The owner asked for a
 *  point of space between them on 2026-12-18 (T125), and replaced it with an overlap of 4 on
 *  2026-12-21 (T337: "Let's ship the current values: 9 for icon to label, and -4 for submenu
 *  gap."). */
export const SUBMENU_GAP = -4;
