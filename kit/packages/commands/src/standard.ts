// The commands every app has, which a menu names by role (menu.ts): undo and redo, the clipboard,
// select all, and the app's and the window's own. Their shortcuts are each platform's
// conventions (docs/commands.md, "Platforms"); an app spreads STANDARD_SHORTCUTS into its table.
import { t } from "@rouge-kit/intl";
import { command } from "./command.ts";

//
// Constants.
//

export const Undo = command("edit.undo", { title: t`Undo` });
export const Redo = command("edit.redo", { title: t`Redo` });
export const Cut = command("edit.cut", { title: t`Cut` });
export const Copy = command("edit.copy", { title: t`Copy` });
export const Paste = command("edit.paste", { title: t`Paste` });
export const SelectAll = command("edit.select-all", { title: t`Select All` });
export const Settings = command("app.settings", { title: t`Settings…` });
export const Hide = command("app.hide", { title: t`Hide` });
export const Quit = command("app.quit", { title: t`Quit` });
export const CloseWindow = command("window.close", { title: t`Close Window` });
export const Minimize = command("window.minimize", { title: t`Minimize` });
export const Zoom = command("window.zoom", { title: t`Zoom` });

export const STANDARD_COMMANDS = [Undo, Redo, Cut, Copy, Paste, SelectAll, Settings, Hide, Quit, CloseWindow, Minimize, Zoom] as const;

/** Each platform's own: macOS's from its guidelines (D63), the others' from Windows and the
 *  Linux desktops, which agree on these. */
export const STANDARD_SHORTCUTS = {
  "edit.undo": "Mod+Z",
  "edit.redo": "Mod+Shift+Z",
  "edit.cut": "Mod+X",
  "edit.copy": "Mod+C",
  "edit.paste": "Mod+V",
  "edit.select-all": "Mod+A",
  "app.settings": { mac: "Mod+,", default: "none" },
  "app.hide": { mac: "Mod+H", default: "none" },
  // Elsewhere than macOS, Alt+F4 closes the window through the window manager, not the app.
  "app.quit": "Mod+Q",
  "window.close": "Mod+W",
  "window.minimize": { mac: "Mod+M", default: "none" },
  "window.zoom": "none",
} as const;

/** Windows' Redo, which Linux apps accept too. */
export const STANDARD_ALTERNATES = {
  "edit.redo": { mac: "none", default: "Mod+Y" },
} as const;
