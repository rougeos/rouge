// Software's commands and menus (T2982, T3035).
import {
  Back, CloseWindow, command, Copy, Cut, defineShortcuts, item, Paste, Quit, Redo, role, SelectAll, separator,
  STANDARD_ALTERNATES, STANDARD_SHORTCUTS, Undo, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const CheckForUpdates = command("software.checkForUpdates", { title: t`Check for Updates` });
export const FindApps = command("edit.find", { title: t`Find` });

export const STORE_KEYMAP = defineShortcuts([
  CheckForUpdates, FindApps, Back, Undo, Redo, Cut, Copy, Paste, SelectAll, CloseWindow, Quit,
], {
  "software.checkForUpdates": "none",
  "edit.find": "Mod+F",
  "go.back": STANDARD_SHORTCUTS["go.back"],
  "edit.undo": STANDARD_SHORTCUTS["edit.undo"],
  "edit.redo": STANDARD_SHORTCUTS["edit.redo"],
  "edit.cut": STANDARD_SHORTCUTS["edit.cut"],
  "edit.copy": STANDARD_SHORTCUTS["edit.copy"],
  "edit.paste": STANDARD_SHORTCUTS["edit.paste"],
  "edit.selectAll": STANDARD_SHORTCUTS["edit.selectAll"],
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
}, {
  "go.back": STANDARD_ALTERNATES["go.back"],
  "edit.redo": STANDARD_ALTERNATES["edit.redo"],
});

export const STORE_MENUS: readonly MenuBarMenu[] = [
  { title: t`Software`, items: [item(CheckForUpdates), separator, role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [role("close")] },
  {
    title: t({ context: "menu title" })`Edit`,
    items: [
      role("undo"), role("redo"), separator, role("cut"), role("copy"), role("paste"), role("selectAll"), separator,
      item(FindApps),
    ],
  },
  { title: t({ context: "menu title" })`Go`, items: [item(Back)] },
];
