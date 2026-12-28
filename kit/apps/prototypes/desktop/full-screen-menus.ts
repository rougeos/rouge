// The menus of the stand-in apps under the bar in full screen (T1639): first the app's own, under
// its name as on a Mac, then the standard items every app has. None of them does anything here.
import { CloseWindow, defineShortcuts, Hide, item, Quit, role, separator, Settings, STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS, type MenuBarMenu } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const FULL_SCREEN_KEYMAP = defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS, STANDARD_ALTERNATES);

export const fullScreenMenus = (name: string): readonly MenuBarMenu[] => [
  { title: name, items: [item(Settings), separator, item(Hide), item(Quit)] },
  { title: t`File`, items: [item(CloseWindow)] },
  { title: t`Edit`, items: [role("undo"), role("redo"), separator, role("cut"), role("copy"), role("paste"), role("selectAll")] },
  { title: t`Window`, items: [role("minimize"), role("zoom")] },
];
