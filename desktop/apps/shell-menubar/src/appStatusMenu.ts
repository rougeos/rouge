// The menu of an app's icon in the bar (T2301): always first a section of the bar's, with the app's name over
// it, Open and the row that ends the app (useAppStatusMenu.ts), and under it the app's own rows. Those may come late, or change
// as they are looked at: so they move nothing of the bar's from under the pointer.
import { appMenuEntries, type MenuEntry } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { AppStatusMenuController } from "./useAppStatusMenu.ts";

/** Its values are `open`, `quit` or `quitByForce`, and those of `appMenuEntries` for the app's rows. */
export function appStatusMenu(name: string, menu: Pick<AppStatusMenuController, "app" | "quitRow" | "hasQuitFailed">): MenuEntry[] {
  const { app, quitRow, hasQuitFailed } = menu;
  // (What a window has that is not saved is lost: the dock's words for it.)
  const force = { value: "quitByForce", label: t`Force Quit`, isDestructive: true };
  const rows = app.state === "silent" ? [{ value: "silent", label: t`${name} is not answering`, isDisabled: true }] : appMenuEntries(app.rows);
  return [
    // (No row of an app's is a heading, so none can be taken for this one.)
    { group: hasQuitFailed ? t.string`${name} could not quit` : name },
    { value: "open", label: t`Open` },
    // (Force Quit while Option is held, as on every Quit of the dock's.)
    ...(quitRow === "none" ? [] : [quitRow === "quit" ? { value: "quit", label: t`Quit`, alternate: force } : force]),
    ...(rows.length > 0 ? [{ separator: true as const }] : []),
    ...rows,
  ];
}
