// A menu tree of commands (@rouge-kit/commands) as the entries every menu draws (menu-entry.ts):
// the shared step of CommandMenu, CommandContextMenu and CommandMenuBar.
import type { ResolvedMenuItem } from "@rouge-kit/commands";
import type { MenuEntry } from "./menu-entry.ts";

/** The entries of resolved items: an item that cannot run is drawn disabled, never hidden (D63),
 *  and one that its handler leaves out is not there; an entry's value is its item's place in the
 *  tree, which the registry runs. */
export function commandEntries(items: readonly ResolvedMenuItem[]): MenuEntry[] {
  const entries: MenuEntry[] = [];
  for (const it of items) {
    if (it.kind === "separator") {
      // None at the start, and no two together: a row between may have been left out.
      const before = entries.at(-1);
      if (before && !("separator" in before)) {
        entries.push({ separator: true });
      }
    } else if (it.kind === "submenu") {
      entries.push({ value: it.value, label: it.title, submenu: commandEntries(it.items) });
    } else if (!it.isHidden) {
      entries.push({ value: it.value, label: it.title, shortcut: it.shortcut, isDisabled: !it.isEnabled, isChecked: it.isChecked, isDestructive: it.isDestructive });
    }
  }
  const last = entries.at(-1);
  return last && "separator" in last ? entries.slice(0, -1) : entries;
}
