// The header navigation's commands (T545; kit/docs/commands.md): Back and Forward, with the keys
// every Mac user knows (Command-[ and Command-], Finder's and System Settings'), and the Go menu
// that names them. The window registers a handler for each (pageCommands.tsx); the header's
// buttons read them, so a key, the menu and a button cannot disagree.
//
// Not here, because the framework has no event for them yet: the mouse's back and forward
// buttons, and a two-finger swipe on a touchpad (both are told to the coordinator, T545).
import {
  command, defineShortcuts, item, STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const Back = command("go.back", { title: t`Back` });
export const Forward = command("go.forward", { title: t`Forward` });

export const PAGE_COMMANDS = [...STANDARD_COMMANDS, Back, Forward] as const;

/** Every command has an entry: the types say which one is missing. */
export const PAGE_KEYMAP = defineShortcuts(PAGE_COMMANDS, {
  ...STANDARD_SHORTCUTS,
  "go.back": "Mod+[",
  "go.forward": "Mod+]",
}, STANDARD_ALTERNATES);

/** The Go menu, which the desktop's global bar draws (D80). */
export const PAGE_MENUS: readonly MenuBarMenu[] = [
  { title: t`Go`, items: [item(Back), item(Forward)] },
];
