// The commands every app has, which a menu names by role (menu.ts): undo and redo, the clipboard,
// select all, and the app's and the window's own. Their shortcuts are each platform's
// conventions (docs/commands.md, "Platforms"); an app spreads STANDARD_SHORTCUTS into its table.
import { command } from "./command.ts";

//
// Constants.
//

export const Undo = command("edit.undo", { title: "Undo" });
export const Redo = command("edit.redo", { title: "Redo" });
export const Cut = command("edit.cut", { title: "Cut" });
export const Copy = command("edit.copy", { title: "Copy" });
export const Paste = command("edit.paste", { title: "Paste" });
export const SelectAll = command("edit.select-all", { title: "Select All" });
export const Settings = command("app.settings", { title: "Settings…" });
export const Hide = command("app.hide", { title: "Hide" });
export const Quit = command("app.quit", { title: "Quit" });
export const CloseWindow = command("window.close", { title: "Close Window" });
export const Minimize = command("window.minimize", { title: "Minimize" });
export const Zoom = command("window.zoom", { title: "Zoom" });

export const STANDARD_COMMANDS = [Undo, Redo, Cut, Copy, Paste, SelectAll, Settings, Hide, Quit, CloseWindow, Minimize, Zoom] as const;

/** Each platform's own: macOS's from its guidelines (D63), the others' from Windows and the
 *  Linux desktops, which agree on these. */
export const STANDARD_SHORTCUTS = {
  "edit.undo": "Primary+Z",
  "edit.redo": "Primary+Shift+Z",
  "edit.cut": "Primary+X",
  "edit.copy": "Primary+C",
  "edit.paste": "Primary+V",
  "edit.select-all": "Primary+A",
  "app.settings": { mac: "Primary+,", default: "none" },
  "app.hide": { mac: "Primary+H", default: "none" },
  // Elsewhere than macOS, Alt+F4 closes the window through the window manager, not the app.
  "app.quit": "Primary+Q",
  "window.close": "Primary+W",
  "window.minimize": { mac: "Primary+M", default: "none" },
  "window.zoom": "none",
} as const;

/** Windows' Redo, which Linux apps accept too. */
export const STANDARD_ALTERNATES = {
  "edit.redo": { mac: "none", default: "Primary+Y" },
} as const;
