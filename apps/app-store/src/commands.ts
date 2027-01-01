// Software's commands and menus (T2982).
import { CloseWindow, command, defineShortcuts, item, Quit, role, separator, STANDARD_SHORTCUTS, type MenuBarMenu } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const CheckForUpdates = command("software.checkForUpdates", { title: t`Check for Updates` });

export const KEYMAP = defineShortcuts([CheckForUpdates, CloseWindow, Quit], {
  "software.checkForUpdates": "none",
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
});

export const MENUS: readonly MenuBarMenu[] = [
  { title: t`Software`, items: [item(CheckForUpdates), separator, role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [role("close")] },
];
