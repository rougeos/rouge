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

// Commands that many apps have and not every app: an app that has one declares it from here, and
// takes its key, one entry at a time, from SHARED_SHORTCUTS. They are in neither STANDARD_COMMANDS
// nor STANDARD_SHORTCUTS, so an app that spreads those gets none of their keys.

/** Takes the keyboard to where the app searches (`<SearchField findCommand={Find}>`). */
export const Find = command("edit.find", { title: t`Find` });
export const Reload = command("view.reload", { title: t`Reload` });
export const ZoomIn = command("view.zoomIn", { title: t`Zoom In` });
export const ZoomOut = command("view.zoomOut", { title: t`Zoom Out` });
export const ActualSize = command("view.actualSize", { title: t`Actual Size` });
/** The app that has it binds its key (Mod+9 in Preview): elsewhere Mod+9 is the ninth tab. */
export const ZoomToFit = command("view.zoomToFit", { title: t`Zoom to Fit` });
/** Shows or hides the column at the window's start. Its handler says which the item does, with
 *  `title` (`` t`Hide Sidebar` ``, or the column's own name). */
export const ToggleSidebar = command("view.toggleSidebar", { title: t`Show Sidebar` });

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

/** The keys of the shared commands. Not to be spread: an app names the
 *  entry of each command it has (a table that names a command the app did not declare throws). */
export const SHARED_SHORTCUTS = {
  "edit.find": "Mod+F",
  "view.reload": "Mod+R",
  "view.zoomIn": "Mod++",
  "view.zoomOut": "Mod+-",
  "view.actualSize": "Mod+0",
  // With Command chosen, Command-Option-S is the desktop's switch for the screen reader (D478),
  // which the compositor takes before any app: the key is Control-Command-S there.
  "view.toggleSidebar": { mac: "Ctrl+Mod+S", default: "Alt+Mod+S" },
} as const;

/** Zoom In is also the key with = on it, without Shift. */
export const SHARED_ALTERNATES = {
  "view.zoomIn": "Mod+=",
} as const;
