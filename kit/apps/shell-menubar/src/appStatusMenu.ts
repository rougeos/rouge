// The menu of an app's icon in the bar (T2301): the app's own rows, and after them, always, a section of
// the bar's, with the app's name over it and a Quit that needs nothing of the app.
import type { MenuEntry } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { AppStatusMenuController } from "./useAppStatusMenu.ts";

//
// Types.
//

/** A row as the app tells it. */
export interface AppMenuRow {
  readonly id: number;
  readonly title?: string;
  readonly isSeparator?: boolean;
  readonly isDisabled?: boolean;
  readonly isMarked?: boolean;
  /** It is a menu of its own. */
  readonly isMenu?: boolean;
  readonly items?: readonly AppMenuRow[];
}

/** The app's rows; none while they are read, or where it has no menu. */
export type AppMenuRows = { readonly kind: "none" } | { readonly kind: "silent" } | { readonly kind: "rows"; readonly rows: readonly AppMenuRow[] };

//
// Constants.
//

/** The most rows shown of one menu. */
const MOST = 60;

//
// Menu.
//

/** Its values are `open`, `quit` or `quitByForce`, and `row:` and its number for a row of the app's. */
export function appStatusMenu(name: string, menu: Pick<AppStatusMenuController, "app" | "hasWindow" | "hasQuitFailed">): MenuEntry[] {
  const { app, hasWindow, hasQuitFailed } = menu;
  const rows = app.kind === "rows" ? entriesOf(app.rows) : app.kind === "silent" ? [{ value: "silent", label: t`${name} is not answering`, isDisabled: true }] : [];
  return [
    ...rows,
    ...(rows.length > 0 ? [{ separator: true as const }] : []),
    // (No row of an app's is a heading, so none can be taken for this one.)
    { group: hasQuitFailed ? t.string`${name} could not quit` : name },
    { value: "open", label: t`Open` },
    // (What a window has that is not saved is lost: the dock's words for it.)
    hasWindow ? { value: "quitByForce", label: t`Force Quit`, isDestructive: true } : { value: "quit", label: t`Quit` },
  ];
}

/** The number of the app's row that a value is of. */
export function appRowOf(value: string): number | undefined {
  return value.startsWith("row:") ? Number(value.slice(4)) : undefined;
}

function entriesOf(rows: readonly AppMenuRow[]): MenuEntry[] {
  const entries: MenuEntry[] = [];
  for (const { id, title, isSeparator, isDisabled, isMarked, isMenu, items } of rows.slice(0, MOST)) {
    if (isSeparator) {
      // (None at the start, and no two together: a row between may have been hidden.)
      const before = entries.at(-1);
      if (before && !("separator" in before)) {
        entries.push({ separator: true });
      }
    } else if (title) {
      const submenu = isMenu ? entriesOf(items ?? []) : undefined;
      entries.push({
        value: `row:${id}`,
        label: title,
        isDisabled: isDisabled || submenu?.length === 0,
        isChecked: isMarked,
        submenu: submenu?.length ? submenu : undefined,
      });
    }
  }
  const last = entries.at(-1);
  return last && "separator" in last ? entries.slice(0, -1) : entries;
}
