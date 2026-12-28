// The commands in an app's menus: a flat list, in the menus' order, each with its place in them.
import { shortcutOfKeys } from "@rouge-kit/commands";
import type { AppMenu } from "@rouge-kit/shell-app-menus";
import type { AppMenuRow } from "@rouge-kit/system";
import type { AppCommand } from "./useAppCommands.ts";

/** Those in `rows`, which are at `place`. What is in a menu that cannot be opened cannot run. */
export function commandsOf(menu: AppMenu, rows: readonly AppMenuRow[], place: readonly string[] = [], isShut = false): AppCommand[] {
  return rows.flatMap(row => {
    const { id, title, mark, shortcut, items = [] } = row;
    const isDisabled = isShut || row.isDisabled;
    if (row.isMenu) {
      return commandsOf(menu, items, [...place, title], isDisabled);
    }
    return row.isSeparator || title === "" ? [] : [{
      id: String(id), name: title, place, shortcut: shortcut && shortcutOfKeys(shortcut), isChecked: mark && row.isMarked === true, isDisabled, menu,
    }];
  });
}
