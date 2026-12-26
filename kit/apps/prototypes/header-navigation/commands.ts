// The header navigation's commands (T545; kit/docs/commands.md): the library's own Back and Forward,
// with the keys every Mac user knows (Command-[ and Command-], Finder's and System Settings') and the
// mouse's back and forward buttons, and the Go menu that names them. The window registers a handler
// for each (pageCommands.tsx); the header's buttons read them, so a key, the menu and a button cannot
// disagree.
import { Back, defineShortcuts, Forward, item, STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS, type MenuBarMenu } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const PAGE_KEYMAP = defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS, STANDARD_ALTERNATES);

/** The Go menu, which the desktop's global bar draws (D80). */
export const PAGE_MENUS: readonly MenuBarMenu[] = [
  { title: t`Go`, items: [item(Back), item(Forward)] },
];
