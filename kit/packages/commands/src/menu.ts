// Menus as data over commands (docs/commands.md, "Menus"): a tree of items, each a command, a
// submenu, a separator, or a platform role. The menu bar, a menu button and a context menu are
// drawn from a tree and the registry's state, so an item and its shortcut cannot disagree.
import type { Command, InputOf } from "./command.ts";
import { CloseWindow, Copy, Cut, Hide, Minimize, Paste, Quit, Redo, SelectAll, Settings, Undo, Zoom } from "./standard.ts";

//
// Types.
//

/** What the platform does itself where the app handles nothing: the clipboard and editing in the
 *  focused text field, the app's and the window's own actions. */
export type MenuRole = "undo" | "redo" | "cut" | "copy" | "paste" | "select-all" | "settings" | "hide" | "quit" | "close" | "minimize" | "zoom";

export type MenuItem =
  | { readonly kind: "command"; readonly command: Command; readonly input?: unknown; readonly title?: string }
  | { readonly kind: "role"; readonly role: MenuRole }
  | { readonly kind: "submenu"; readonly title: string; readonly items: readonly MenuItem[] }
  | { readonly kind: "separator" };

/** One menu of a menu bar. */
export interface MenuBarMenu {
  readonly title: string;
  readonly items: readonly MenuItem[];
}

/** An item as drawn now: its title, its shortcut in the components' notation, its state. */
export type ResolvedMenuItem =
  | {
    readonly kind: "command";
    /** Where it is in its tree ("2.0"): what a drawn menu hands back when it is chosen. */
    readonly value: string;
    readonly id: string;
    readonly title: string;
    readonly shortcut: string | undefined;
    readonly isEnabled: boolean;
    readonly isChecked: boolean | undefined;
    /** A role's item that nothing handles: the platform's own stands in. */
    readonly isRole: boolean;
  }
  | { readonly kind: "submenu"; readonly value: string; readonly title: string; readonly items: readonly ResolvedMenuItem[] }
  | { readonly kind: "separator" };

//
// Constants.
//

export const ROLE_COMMANDS: Record<MenuRole, Command> = {
  "undo": Undo, "redo": Redo, "cut": Cut, "copy": Copy, "paste": Paste, "select-all": SelectAll,
  "settings": Settings, "hide": Hide, "quit": Quit, "close": CloseWindow, "minimize": Minimize, "zoom": Zoom,
};

/** An item that runs a command; with an input when the command takes one, and a title when the
 *  item says more than the command (Go > Documents for `go.place`). */
export function item<C extends Command>(c: C, options?: { readonly input?: InputOf<C>; readonly title?: string }): MenuItem {
  return { kind: "command", command: c, input: options?.input, title: options?.title };
}

export function submenu(title: string, items: readonly MenuItem[]): MenuItem {
  return { kind: "submenu", title, items };
}

export const separator: MenuItem = { kind: "separator" };

/** The platform's item for a role, standing in where nothing handles its command. */
export function role(r: MenuRole): MenuItem {
  return { kind: "role", role: r };
}

/** The item at a resolved item's `value`, or undefined. */
export function itemAt(items: readonly MenuItem[], value: string): MenuItem | undefined {
  let list: readonly MenuItem[] = items;
  let found: MenuItem | undefined;
  for (const part of value.split(".")) {
    found = list[Number(part)];
    if (!found) {
      return undefined;
    }
    list = found.kind === "submenu" ? found.items : [];
  }
  return found;
}
