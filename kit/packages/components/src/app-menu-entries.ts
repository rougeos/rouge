// The rows of a menu that belongs to a program of its own, as entries of ours (T741, T2301).
import { shortcutOfKeys } from "@rouge-kit/commands";
import type { AppMenuRow } from "@rouge-kit/system";
import type { MenuEntry } from "./menu-entry.ts";

const ROW = "row:";

/** The entries for these rows. Each one's value is of its row (`appMenuRowOf`), and none is a heading, so that
 *  none can be taken for one of ours. A radio mark is drawn as a check, and a shortcut is only shown. */
export function appMenuEntries(rows: readonly AppMenuRow[]): MenuEntry[] {
  const entries: MenuEntry[] = [];
  for (const { id, title, isSeparator, isDisabled, isMarked, shortcut, isMenu, items } of rows) {
    if (isSeparator) {
      // (None at the start, and no two together: a row between may have been hidden.)
      const before = entries.at(-1);
      if (before && !("separator" in before)) {
        entries.push({ separator: true });
      }
    } else if (title) {
      const submenu = isMenu ? appMenuEntries(items ?? []) : undefined;
      entries.push({
        value: `${ROW}${id}`,
        label: title,
        shortcut: shortcut && !isMenu ? shortcutOfKeys(shortcut) : undefined,
        isDisabled: isDisabled || submenu?.length === 0,
        isChecked: isMarked,
        submenu: submenu?.length ? submenu : undefined,
      });
    }
  }
  const last = entries.at(-1);
  return last && "separator" in last ? entries.slice(0, -1) : entries;
}

/** The number of the row that an entry's value is of; undefined for an entry of ours. */
export function appMenuRowOf(value: string): number | undefined {
  return value.startsWith(ROW) ? Number(value.slice(ROW.length)) : undefined;
}
