// The commands every app has, most of which a menu names by role (menu.ts): undo and redo, the
// clipboard, select all, back and forward, and the app's and the window's own. Their shortcuts are
// each platform's conventions (docs/commands.md, "The platforms"); an app spreads STANDARD_SHORTCUTS
// into its table.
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
export const SelectAll = command("edit.selectAll", { title: t`Select All` });
/** The place before, in a window that keeps where the person has been: from a key, a button of the
 *  app's, or the mouse's back button. */
export const Back = command("go.back", { title: t`Back` });
/** The place gone back from: as `Back`, with the mouse's forward button. */
export const Forward = command("go.forward", { title: t`Forward` });
export const Settings = command("app.settings", { title: t`Settings…` });
export const Hide = command("app.hide", { title: t`Hide` });
export const Quit = command("app.quit", { title: t`Quit` });
export const CloseWindow = command("window.close", { title: t`Close Window` });
export const Minimize = command("window.minimize", { title: t`Minimize` });
export const Zoom = command("window.zoom", { title: t`Zoom` });
/** Shows the selected file in a `<QuickLook>`, or dismisses it: handled by the app, in its list's
 *  scope. */
export const ShowQuickLook = command("file.quickLook", { title: t`Quick Look` });
/** Dismisses the panel: handled by `<QuickLook>` itself while it is shown. */
export const CloseQuickLook = command("file.closeQuickLook", { title: t`Close Quick Look` });

/** The page before, in a document shown a page at a time or in a column of pages: handled by
 *  `<QuickLook>` itself while it shows one. */
export const PreviousPage = command("go.previousPage", { title: t`Previous Page` });
export const NextPage = command("go.nextPage", { title: t`Next Page` });

export const STANDARD_COMMANDS = [Undo, Redo, Cut, Copy, Paste, SelectAll, Back, Forward, Settings, Hide, Quit, CloseWindow, Minimize, Zoom, ShowQuickLook, CloseQuickLook, PreviousPage, NextPage] as const;

/** Each platform's own: macOS's from its guidelines (D63), the others' from Windows and the
 *  Linux desktops, which agree on these. */
export const STANDARD_SHORTCUTS = {
  "edit.undo": "Mod+Z",
  "edit.redo": "Mod+Shift+Z",
  "edit.cut": "Mod+X",
  "edit.copy": "Mod+C",
  "edit.paste": "Mod+V",
  "edit.selectAll": "Mod+A",
  "go.back": "Mod+[",
  "go.forward": "Mod+]",
  "app.settings": { mac: "Mod+,", default: "none" },
  "app.hide": { mac: "Mod+H", default: "none" },
  // Elsewhere than macOS, Alt+F4 closes the window through the window manager, not the app.
  "app.quit": "Mod+Q",
  "window.close": "Mod+W",
  "window.minimize": { mac: "Mod+M", default: "none" },
  "window.zoom": "none",
  // Once a press: held, it would show and dismiss the panel at each repetition.
  "file.quickLook": { key: "Space", modifiers: [], doesRepeat: false },
  "file.closeQuickLook": "Escape",
  "go.previousPage": "PageUp",
  "go.nextPage": "PageDown",
} as const;

/** What Windows and the Linux desktops use beside these: their Redo, and their Back and Forward. A
 *  field that has the focus keeps Alt with an arrow, to move by a word. */
export const STANDARD_ALTERNATES = {
  "edit.redo": { mac: "none", default: "Mod+Y" },
  "go.back": { mac: "none", default: "Alt+Left" },
  "go.forward": { mac: "none", default: "Alt+Right" },
} as const;
