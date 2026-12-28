// What a secondary press on an app in the dock offers, and the words for how the app is (T780): its
// windows, each brought forward by its line, the one in front checked and a minimized one named as such.
// One that is slow to open, does not answer or ended by a fault says so in its menu's first line.
import { t, type Text } from "@rouge-kit/intl";
import type { MenuEntry } from "@rouge-kit/components";
import type { ToldWindow } from "@rouge-kit/shell-feed";
import { hasEnded, type DockApp, type DockCondition } from "./dockRow.ts";

//
// Constants.
//

/** A value that starts with this names a window, by its number. */
export const WINDOW_VALUE = "window:";

/** So many characters of a title at most: a menu is as wide as its longest line. */
const TITLE_MAX = 60;

//
// Menus.
//

/** Its values are a window's, `open`, `dismiss`, `quit` and `keep`. */
export function appMenu({ name, isKept, windows }: Pick<DockApp, "name" | "isKept" | "windows">, condition: DockCondition): MenuEntry[] {
  const kept: MenuEntry[] = [{ separator: true }, { value: "keep", label: t`Keep in Dock`, isChecked: isKept }];
  if (condition === "running" && windows.length > 0) {
    return [...windows.map((window): MenuEntry => ({ value: `${WINDOW_VALUE}${window.window}`, label: lineOfWindow(window, name), isChecked: window.isInFront })), ...kept];
  }
  if (condition === "closed" || condition === "running") {
    return [{ value: "open", label: t`Open` }, ...kept];
  }
  if (hasEnded(condition)) {
    // Dismiss takes the mark away, and no more.
    return [{ group: lineOf(name, condition) }, { value: "open", label: t`Open` }, { value: "dismiss", label: t`Dismiss` }, ...kept];
  }
  return [{ group: lineOf(name, condition) }, { value: "quit", label: t`Force Quit`, isDestructive: true }, ...kept];
}

/** Of a minimized window: a press on it does the same. */
export const windowMenu = (): MenuEntry[] => [{ value: "bring", label: t`Bring Back` }];

function lineOfWindow({ title, isMinimized }: ToldWindow, name: string): Text {
  const label = windowLabel(title) || name;
  return isMinimized ? t`${label} (minimized)` : label;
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
