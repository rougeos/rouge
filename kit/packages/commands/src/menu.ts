// Menus as data over commands (docs/commands.md, "Menus"): a tree of items, each a command, a
// submenu, a separator, or a platform role. The menu bar, a menu button and a context menu are
// drawn from a tree and the registry's state, so an item and its shortcut cannot disagree.
import { sourceOf, type Text } from "@rouge-kit/intl";
import type { Command, InputOf } from "./command.ts";
import { CloseWindow, Copy, Cut, Hide, Minimize, Paste, Quit, Redo, SelectAll, Settings, Undo, Zoom } from "./standard.ts";

//
// Types.
//

/** What the platform has an item for: the clipboard and editing, which the text field with the focus
 *  does itself, and the app's and the window's own actions. */
export type MenuRole = "undo" | "redo" | "cut" | "copy" | "paste" | "selectAll" | "settings" | "hide" | "quit" | "close" | "minimize" | "zoom";

export type MenuItem =
  | { readonly kind: "command"; readonly command: Command; readonly input?: unknown; readonly title?: Text; readonly isDestructive?: boolean }
  | { readonly kind: "role"; readonly role: MenuRole }
  | { readonly kind: "submenu"; readonly title: Text; readonly items: readonly MenuItem[] }
  | { readonly kind: "separator" };

/** One menu of a menu bar. */
export interface MenuBarMenu {
  readonly title: Text;
  readonly items: readonly MenuItem[];
}

/** An item as drawn now: its title, its shortcut in the components' notation, its state. */
export type ResolvedMenuItem =
  | {
    readonly kind: "command";
    /** Names it in a drawn menu (`itemNamer`): what the menu hands back when it is chosen. */
    readonly value: string;
    readonly id: string;
    readonly title: Text;
    readonly shortcut: string | undefined;
    readonly isEnabled: boolean;
    readonly isChecked: boolean | undefined;
    /** A role's item that nothing handles: the platform's own stands in. */
    readonly isRole: boolean;
    /** The item destroys something (delete): a menu draws it in the danger color. */
    readonly isDestructive?: boolean;
    /** Its handler leaves it out of menus: no menu draws it and none is published. */
    readonly isHidden?: boolean;
  }
  | { readonly kind: "submenu"; readonly value: string; readonly title: Text; readonly items: readonly ResolvedMenuItem[] }
  | { readonly kind: "separator" };

/** An item of a menu bar as its window publishes it: with its number (CommandRegistry.runMenuItem). */
export type PublishedMenuItem = { readonly number: number } & (
  | Exclude<ResolvedMenuItem, { readonly kind: "submenu" }>
  | { readonly kind: "submenu"; readonly value: string; readonly title: Text; readonly items: readonly PublishedMenuItem[] }
);

//
// Constants.
//

export const ROLE_COMMANDS: Record<MenuRole, Command> = {
  "undo": Undo, "redo": Redo, "cut": Cut, "copy": Copy, "paste": Paste, "selectAll": SelectAll,
  "settings": Settings, "hide": Hide, "quit": Quit, "close": CloseWindow, "minimize": Minimize, "zoom": Zoom,
};

/** An item's options: a command that takes an input is put in a menu only with its input. */
export type ItemOptions<C extends Command> = [InputOf<C>] extends [void]
  ? [options?: { readonly title?: Text; readonly isDestructive?: boolean }]
  : [options: { readonly input: InputOf<C>; readonly title?: Text; readonly isDestructive?: boolean }];

/** An item that runs a command; with an input when the command takes one, and a title when the
 *  item says more than the command (Go > Documents for `go.place`); `isDestructive` when what it
 *  does destroys something. */
export function item<C extends Command>(c: C, ...options: ItemOptions<C>): MenuItem {
  const o = options[0] as { readonly input?: unknown; readonly title?: Text; readonly isDestructive?: boolean } | undefined;
  return { kind: "command", command: c, input: o?.input, title: o?.title, isDestructive: o?.isDestructive };
}

export function submenu(title: Text, items: readonly MenuItem[]): MenuItem {
  return { kind: "submenu", title, items };
}

export const separator: MenuItem = { kind: "separator" };

/** Every item of a tree, each before what is in it. */
export function inOrder(items: readonly MenuItem[]): readonly MenuItem[] {
  return items.flatMap(it => (it.kind === "submenu" ? [it, ...inOrder(it.items)] : [it]));
}

/** The platform's item for a role, standing in where nothing handles its command. */
export function role(r: MenuRole): MenuItem {
  return { kind: "role", role: r };
}

/** An item's value in a drawn menu: its command's id, with its own title after a colon when it
 *  has one (`go.place:documents`); a submenu's, its title. Readable, so a check can name a row,
 *  and the same in every language: a title's English, not its translation. */
export function valueOf(it: MenuItem): string {
  if (it.kind === "submenu") {
    return `menu:${slug(it.title)}`;
  }
  if (it.kind === "role") {
    return ROLE_COMMANDS[it.role].id;
  }
  if (it.kind === "command") {
    return it.title ? `${it.command.id}:${slug(it.title)}` : it.command.id;
  }
  return "";
}

const slug = (title: Text) => sourceOf(title).toLowerCase().replace(/[^\p{L}\p{M}\p{N}]+/gu, "-").replace(/^-|-$/g, "");

/** Names the items of one tree, asked for each before what is in it. An item's name is its value;
 *  where an earlier item has the same and runs something else (two files of one name), it is
 *  followed by which of them this is: `go.place:notes~2`. */
export function itemNamer(): (it: MenuItem) => string {
  const named = new Map<string, MenuItem[]>();
  return it => {
    const value = valueOf(it);
    const same = named.get(value) ?? [];
    named.set(value, same);
    const known = same.findIndex(other => isAlike(other, it));
    const at = known < 0 ? same.push(it) - 1 : known;
    return at === 0 ? value : `${value}~${at + 1}`;
  };
}

/** Whether two items with one value, and so one command, run the same. */
function isAlike(a: MenuItem, b: MenuItem): boolean {
  return a.kind !== "submenu" && b.kind !== "submenu" && inputOf(a) === inputOf(b);
}

const inputOf = (it: MenuItem) => (it.kind === "command" ? it.input : undefined);

/** The item with this name in a tree (items that share one run the same command alike). */
export function itemAt(items: readonly MenuItem[], name: string, nameOf = itemNamer()): MenuItem | undefined {
  for (const it of items) {
    if (it.kind === "separator") {
      continue;
    }
    if (nameOf(it) === name) {
      return it;
    }
    const inner = it.kind === "submenu" ? itemAt(it.items, name, nameOf) : undefined;
    if (inner) {
      return inner;
    }
  }
  return undefined;
}
