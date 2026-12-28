// What a secondary press on something in the dock offers (T780). An app: its windows, what it can
// do for the desktop, and to quit. One that is slow to open, does not answer or quit by a fault says so
// in its menu's first line: the name over its icon stays the app's name (the owner, 2026-12-26: "Keep
// it as the app name."). A folder shown as a list is a menu too, of what is in it.
import { plural, t, type Text } from "@rouge-kit/intl";
import type { MenuEntry } from "@rouge-kit/components";
import { itemCount, type DockApp, type PinnedFolder } from "./dock-apps.ts";
import type { DockPresence, FolderLayout } from "./dock-choices.ts";
import { FILE_GLYPHS } from "./file-glyphs.ts";
import type { AppState, DockWindow } from "./useDockDesktop.ts";

const SEPARATOR: MenuEntry = { separator: true };

/** Values that start with this name a window, which the item brings forward. */
export const WINDOW_VALUE = "window:";

/** So many of a folder's newest items are in it as a list; the rest is in Files. */
const NEWEST = 11;

export function appMenu(app: DockApp, state: AppState, windows: readonly DockWindow[], front: string | undefined, isKept: boolean): MenuEntry[] {
  const kept: MenuEntry[] = [
    { value: "keep", label: t`Keep in Dock`, isChecked: isKept },
    { value: "show", label: t`Show in Files` },
  ];
  const said = appStateText(app, state);
  const first: MenuEntry[] = said ? [{ group: said }] : [];
  if (state === "closed" || state === "ended") {
    return [
      ...first,
      { value: "open", label: t`Open` },
      // Takes the mark of the fault away, and no more.
      ...(state === "ended" ? [{ value: "dismiss", label: t`Dismiss` }] : []),
      SEPARATOR,
      ...kept,
    ];
  }
  if (state === "starting" || state === "late" || state === "stuck") {
    return [...first, { value: "quit", label: t`Force Quit`, isDestructive: true }, SEPARATOR, ...kept];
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

/** The dock's own, on the Apps button. */
export function dockMenu(presence: DockPresence): MenuEntry[] {
  return [
    { value: "hide", label: t`Hide the Dock Automatically`, isChecked: presence === "hides" },
    SEPARATOR,
    { value: "settings", label: t`Dock Settings…` },
  ];
}

/** What a folder shown as a list opens: its newest items, and the folder itself. */
export function folderContents(folder: PinnedFolder): MenuEntry[] {
  const { download, items } = folder;
  const name = download?.name;
  const percent = Math.round((download?.share ?? 0) * 100);
  return [
    { group: t.string`${itemCount(folder)}` },
    ...(download ? [{ value: "download", label: t`${name} (${percent}%)`, icon: FILE_GLYPHS[download.kind], isDisabled: true }] : []),
    ...items.slice(0, NEWEST).map((item): MenuEntry => ({ value: item.id, label: item.name, icon: FILE_GLYPHS[item.kind] })),
    SEPARATOR,
    { value: "files", label: t`Open in Files` },
  ];
}

/** How an app is doing, where that is worth a word. */
export function appStateText(app: DockApp, state: AppState): string | undefined {
  const { name } = app;
  switch (state) {
    case "starting": return t.string`${name} is opening`;
    case "late": return t.string`${name} is taking long to open`;
    case "stuck": return t.string`${name} is not answering`;
    case "ended": return t.string`${name} quit unexpectedly`;
    default: return undefined;
  }
}

function windowLabel(w: DockWindow): Text {
  const { title } = w;
  return w.isMinimized ? t`${title} (minimized)` : title;
}
