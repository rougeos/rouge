// What a secondary press on an app in the dock offers, and the words for how the app is (T780). One that
// is slow to open, does not answer or ended by a fault says so in its menu's first line. Its windows come
// into the menu once the compositor tells them.
import { t, type Text } from "@rouge-kit/intl";
import type { MenuEntry } from "@rouge-kit/components";
import { hasEnded, type DockApp, type DockCondition } from "./dockRow.ts";

//
// Menus.
//

/** Its values are `open`, `dismiss`, `quit` and `keep`. */
export function appMenu({ name, isKept }: Pick<DockApp, "name" | "isKept">, condition: DockCondition): MenuEntry[] {
  const kept: MenuEntry[] = [{ separator: true }, { value: "keep", label: t`Keep in Dock`, isChecked: isKept }];
  if (condition === "closed" || condition === "running") {
    return [{ value: "open", label: t`Open` }, ...kept];
  }
  if (hasEnded(condition)) {
    // Dismiss takes the mark away, and no more.
    return [{ group: lineOf(name, condition) }, { value: "open", label: t`Open` }, { value: "dismiss", label: t`Dismiss` }, ...kept];
  }
  return [{ group: lineOf(name, condition) }, { value: "quit", label: t`Force Quit`, isDestructive: true }, ...kept];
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
  }
}
