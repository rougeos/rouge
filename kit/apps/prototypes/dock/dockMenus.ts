// What a secondary press on something in the dock offers (T780). An app: its windows, what it can
// do for the desktop, and to quit; one that does not answer can only be ended by force, and that is
// what its menu says.
import { t, type Text } from "@rouge-kit/intl";
import type { MenuEntry } from "@rouge-kit/components";
import type { DockApp, PinnedFolder } from "./dock-apps.ts";
import type { FolderLayout } from "./dock-choices.ts";
import type { AppState, DockWindow } from "./useDockDesktop.ts";

const SEPARATOR: MenuEntry = { separator: true };

/** Values that start with this name a window, which the item brings forward. */
export const WINDOW_VALUE = "window:";

export function appMenu(app: DockApp, state: AppState, windows: readonly DockWindow[], front: string | undefined, isKept: boolean): MenuEntry[] {
  const kept: MenuEntry[] = [
    { value: "keep", label: t`Keep in Dock`, isChecked: isKept },
    { value: "show", label: t`Show in Files` },
  ];
  if (state === "closed" || state === "ended") {
    return [
      { value: "open", label: t`Open` },
      // Takes the mark of the fault away, and no more.
      ...(state === "ended" ? [{ value: "dismiss", label: t`Dismiss` }] : []),
      SEPARATOR,
      ...kept,
    ];
  }
  if (state === "starting" || state === "late" || state === "stuck") {
    return [{ value: "quit", label: t`Force Quit`, isDestructive: true }, SEPARATOR, ...kept];
  }
  return [
    ...windows.map((w): MenuEntry => ({ value: `${WINDOW_VALUE}${w.id}`, label: windowLabel(w), isChecked: w.id === front })),
    ...(windows.length > 0 ? [SEPARATOR] : []),
    { value: "new", label: t`New Window` },
    ...(windows.length > 0 ? [{ value: "center", label: t`Move Window to Center` }] : []),
    SEPARATOR,
    ...kept,
    SEPARATOR,
    { value: "quit", label: t`Quit` },
  ];
}

export function folderMenu(folder: PinnedFolder, layout: FolderLayout): MenuEntry[] {
  return [
    { value: "files", label: t`Open in Files` },
    SEPARATOR,
    { value: "grid", label: t`Show as Grid`, isChecked: layout === "grid" },
    { value: "list", label: t`Show as List`, isChecked: layout === "list" },
    SEPARATOR,
    ...(folder.role === "downloads" ? [{ value: "location", label: t`Change Where Downloads Go…` }] : []),
    { value: "remove", label: t`Remove from Dock` },
  ];
}

export function windowMenu(): MenuEntry[] {
  return [{ value: "restore", label: t`Bring Back` }, SEPARATOR, { value: "close", label: t`Close` }];
}

/** An app's name with how it is doing, which is what its icon's name says. */
export function appLabel(app: DockApp, state: AppState): Text {
  const { name } = app;
  switch (state) {
    case "starting": return t`${name} is opening`;
    case "late": return t`${name} is taking long to open`;
    case "stuck": return t`${name} is not answering`;
    case "ended": return t`${name} quit unexpectedly`;
    default: return name;
  }
}

function windowLabel(w: DockWindow): Text {
  const { title } = w;
  return w.isMinimized ? t`${title} (minimized)` : title;
}
