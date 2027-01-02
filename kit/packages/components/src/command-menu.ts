// A menu tree of commands (@rouge-kit/commands) as the entries every menu draws (menu-entry.ts):
// the shared step of CommandMenu, CommandContextMenu and CommandMenuBar.
import type { ResolvedMenuItem } from "@rouge-kit/commands";
import type { MenuEntry } from "./menu-entry.ts";

/** The entries of resolved items: an item that cannot run is drawn disabled, never hidden (D63);
 *  an entry's value is its item's place in the tree, which the registry runs. */
export function commandEntries(items: readonly ResolvedMenuItem[]): MenuEntry[] {
  return items.filter(it => it.kind !== "command" || !it.isHidden).map((it): MenuEntry => {
    if (it.kind === "separator") {
      return { separator: true };
    }
    if (it.kind === "submenu") {
      return { value: it.value, label: it.title, submenu: commandEntries(it.items) };
    }
    return { value: it.value, label: it.title, shortcut: it.shortcut, isDisabled: !it.isEnabled, isChecked: it.isChecked, isDestructive: it.isDestructive };
  });
}
