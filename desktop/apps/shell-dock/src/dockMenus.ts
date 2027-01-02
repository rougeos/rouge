// What a secondary press on an app in the dock offers, and the words for how the app is (T780): its
// windows, each brought forward by its line, the one in front checked and a minimized one named as such.
// Move Window is for the one used last, also of an app that does not answer (T2456, D202).
// Quit is the last line of one that runs (T2501), as far from the others as it can be, and Force Quit while
// Option is held (T2541). With no window there is
// none for a part of the system: such a one goes on unseen by design (D85, D225).
// One that is slow to open, does not answer or ended by a fault says so in its menu's first line. And
// what a folder offers, and lists where it is shown as a menu (T774); and the Trash's and the dock's own menus.
import { plural, t, type Text } from "@rouge-kit/intl";
import type { MenuEntry, MenuItem } from "@rouge-kit/components";
import type { ToldWindow } from "@rouge-kit/shell-feed";
import { canMove, hasEnded, type DockApp, type DockCondition } from "./dockRow.ts";
import type { ShownFolder, ShownItem } from "./folderContents.ts";
import type { FolderView } from "./tables.ts";

//
// Constants.
//

/** A value that starts with this names a window, by its number. */
export const WINDOW_VALUE = "window:";

/** A value that starts with this names an item of a folder, by its id. */
export const ITEM_VALUE = "item:";

/** So many of a folder's newest items are in its menu; the rest is in Files. */
const NEWEST = 11;

/** So many characters of a title at most: a menu is as wide as its longest line. */
const TITLE_MAX = 60;

//
// Menus.
//

/** Its values are a window's, `move`, `open`, `dismiss`, `keep`, `quit` and `quitByForce`. */
export function appMenu({ name, packageName, isKept, isSystem, windows }: Pick<DockApp, "name" | "packageName" | "isKept" | "isSystem" | "windows">, condition: DockCondition): MenuEntry[] {
  const kept: MenuEntry[] = [{ separator: true }, { value: "keep", label: t`Keep in Dock`, isChecked: isKept }];
  const move: MenuEntry[] = windows.some(canMove) ? [{ value: "move", label: t`Move Window` }] : [];
  const quit: MenuEntry[] = windows.length > 0 || !isSystem ? [{ separator: true }, { value: "quit", label: t`Quit`, alternate: forceQuitItem(packageName) }] : [];
  if (condition === "running" && windows.length > 0) {
    const lines = windows.map((window): MenuEntry => ({ value: `${WINDOW_VALUE}${window.window}`, label: lineOfWindow(window, name), isChecked: window.isInFront }));
    return [...lines, ...(move.length > 0 ? [{ separator: true } as const, ...move] : []), ...kept, ...quit];
  }
  if (condition === "closed" || condition === "running") {
    return [{ value: "open", label: t`Open` }, ...kept, ...(condition === "running" ? quit : [])];
  }
  if (hasEnded(condition)) {
    // Dismiss takes the mark away, and no more.
    return [{ group: lineOf(name, condition) }, { value: "open", label: t`Open` }, { value: "dismiss", label: t`Dismiss` }, ...kept];
  }
  return [{ group: lineOf(name, condition) }, ...move, forceQuitItem(packageName), ...kept];
}

/** Force Quit, wherever a menu offers it. It ends a whole program: of an entry of a package that has several
 *  (LibreOffice Calc) it names the package, whose other windows go with it. */
export function forceQuitItem(packageName: string | undefined): MenuItem {
  const label = packageName === undefined ? t`Force Quit` : t`Force Quit ${packageName}`;
  return { value: "quitByForce", label, isDestructive: true };
}

/** The dock's own, on the Apps button. */
export const dockMenu = (isHiding: boolean): MenuEntry[] => [{ value: "hide", label: t`Hide the Dock Automatically`, isChecked: isHiding }];

/** On the Trash: its values are `open` and `empty`. Files asks before it empties. While what is in it is
 *  not known, it only opens. */
export const trashMenu = (isFull: boolean, isUnknown: boolean): MenuEntry[] => [
  { value: "open", label: t`Open` },
  ...(isUnknown ? [] : [{ value: "empty", label: t`Empty Trash…`, isDisabled: !isFull }]),
];

/** Of a minimized window: a press on it does the same. */
export const windowMenu = (): MenuEntry[] => [{ value: "bring", label: t`Bring Back` }];

function lineOfWindow({ title, isMinimized }: ToldWindow, name: string): Text {
  const label = windowLabel(title) || name;
  return isMinimized ? t`${label} (minimized)` : label;
}

/** On a folder: its values are `files`, a view and `remove`, which takes it out of the dock and leaves the
 *  folder as it is. Files can put one back (T2417). */
export function folderMenu(view: FolderView): MenuEntry[] {
  return [
    { value: "files", label: t`Open Folder` },
    { separator: true },
    { value: "grid", label: t`Show as Grid`, isChecked: view === "grid" },
    { value: "list", label: t`Show as List`, isChecked: view === "list" },
    { separator: true },
    { value: "remove", label: t`Remove from Dock` },
  ];
}

/** What a folder shown as a list opens: its newest items, and the folder itself (`files`). */
export function folderList(folder: ShownFolder<unknown>, iconOf: (kind: ShownItem<unknown>["kind"]) => MenuItem["icon"]): MenuEntry[] {
  const items = folder.kind === "read" ? folder.items.slice(0, NEWEST) : [];
  const head = folderNote(folder) ?? (folder.kind === "read" ? itemCount(folder.count) : undefined);
  return [
    ...(head === undefined ? [] : [{ group: String(head) }]),
    ...items.map(({ id, label, kind }): MenuEntry => ({ value: `${ITEM_VALUE}${id}`, label: cutInMiddle(label), icon: iconOf(kind) })),
    { separator: true },
    { value: "files", label: t`Open Folder` },
  ];
}

export const itemCount = (count: number): Text => t`${plural(count, { one: "# item", other: "# items" })}`;

export const itemCountOrMore = (count: number): Text => t`${plural(count, { one: "# item or more", other: "# items or more" })}`;

/** What stands in the place of a folder's items when none can be shown; nothing until it is read. */
export function folderNote({ kind, ...folder }: ShownFolder<unknown>): Text | undefined {
  switch (kind) {
    case "missing":
      return t`This folder is missing`;
    case "unreadable":
      return t`This folder cannot be read`;
    case "read":
      return "count" in folder && folder.count === 0 ? t`This folder is empty` : undefined;
    case "pending":
      return undefined;
  }
}

/** Two files are told apart by their names' ends as by their beginnings. */
function cutInMiddle(name: string): string {
  const characters = Array.from(name);
  const start = Math.ceil((TITLE_MAX - 1) / 2);
  return characters.length > TITLE_MAX ? `${characters.slice(0, start).join("")}…${characters.slice(start + 1 - TITLE_MAX).join("")}` : name;
}

/** A window's title, as long as there is room for. */
export function windowLabel(title: string): string {
  const characters = Array.from(title.trim());
  return characters.length > TITLE_MAX ? `${characters.slice(0, TITLE_MAX - 1).join("").trimEnd()}…` : characters.join("");
}

/** How an app is, after its name; nothing for one that does not run. */
export function appStateText(name: string, condition: DockCondition): Text | undefined {
  return condition === "closed" ? undefined : condition === "running" ? t`Running` : lineOf(name, condition);
}

function lineOf(name: string, condition: Exclude<DockCondition, "closed" | "running">): string {
  switch (condition) {
    case "starting":
      return t.string`${name} is opening`;
    case "late":
      return t.string`${name} is taking long to open`;
    case "stuck":
      return t.string`${name} is not answering`;
    case "ended":
      return t.string`${name} quit unexpectedly`;
    case "unopened":
      return t.string`${name} could not open`;
    case "unasked":
      return t.string`${name} could not ask what it may do`;
    case "changed":
      return t.string`${name} changed while you were asked about it`;
  }
}
