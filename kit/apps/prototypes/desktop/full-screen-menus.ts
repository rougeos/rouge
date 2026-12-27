// The menus of the stand-in apps under the bar in full screen (T1639): the standard items every
// app has, none of which does anything here.
import { CloseWindow, defineShortcuts, item, role, separator, STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS, type MenuBarMenu } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const FULL_SCREEN_KEYMAP = defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS, STANDARD_ALTERNATES);

export const FULL_SCREEN_MENUS: readonly MenuBarMenu[] = [
  { title: t`File`, items: [item(CloseWindow)] },
  { title: t`Edit`, items: [role("undo"), role("redo"), separator, role("cut"), role("copy"), role("paste"), role("selectAll")] },
  { title: t`Window`, items: [role("minimize"), role("zoom")] },
];
