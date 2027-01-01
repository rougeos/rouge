import {
  Back, CloseQuickLook, CloseWindow, command, Copy, defineShortcuts, Paste, Forward, item, NextPage, PreviousPage, role, SelectAll,
  separator, ShowQuickLook, STANDARD_ALTERNATES, STANDARD_SHORTCUTS, Undo, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const Open = command("file.open", { title: t`Open` });
export const NewWindow = command("file.newWindow", { title: t`New Window` });
export const NewFolder = command("file.newFolder", { title: t`New Folder` });
export const Find = command("edit.find", { title: t`Find` });
export const Rename = command("file.rename", { title: t`Rename` });
export const MoveToTrash = command("file.moveToTrash", { title: t`Move to Trash` });
export const DeleteImmediately = command("file.deleteImmediately", { title: t`Delete Immediately…` });
export const EnclosingFolder = command("go.enclosingFolder", { title: t`Enclosing Folder` });

export const FILES_KEYMAP = defineShortcuts([
  Open, NewWindow, NewFolder, Find, Rename, MoveToTrash, DeleteImmediately, Back, Forward, EnclosingFolder, Undo, Copy, Paste, SelectAll, CloseWindow,
  ShowQuickLook, CloseQuickLook, PreviousPage, NextPage,
], {
  "file.open": "Mod+O",
  "file.newWindow": { key: "n", modifiers: ["mod"], doesRepeat: false },
  "file.newFolder": "Mod+Shift+N",
  "edit.find": "Mod+F",
  "file.rename": "Enter",
  "file.moveToTrash": [
    { key: "Backspace", modifiers: ["mod"], doesRepeat: false },
    { key: "Delete", modifiers: [], doesRepeat: false },
  ],
  "file.deleteImmediately": { key: "Backspace", modifiers: ["alt", "mod"], doesRepeat: false },
  "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"],
  "file.closeQuickLook": STANDARD_SHORTCUTS["file.closeQuickLook"],
  "go.back": STANDARD_SHORTCUTS["go.back"],
  "go.forward": STANDARD_SHORTCUTS["go.forward"],
  "go.previousPage": STANDARD_SHORTCUTS["go.previousPage"],
  "go.nextPage": STANDARD_SHORTCUTS["go.nextPage"],
  "go.enclosingFolder": "Mod+Up",
  "edit.undo": { key: "z", modifiers: ["mod"], doesRepeat: false },
  "edit.copy": STANDARD_SHORTCUTS["edit.copy"],
  "edit.paste": STANDARD_SHORTCUTS["edit.paste"],
  "edit.selectAll": "Mod+A",
  "window.close": STANDARD_SHORTCUTS["window.close"],
}, {
  "file.open": "Mod+Down",
  "go.back": STANDARD_ALTERNATES["go.back"],
  "go.forward": STANDARD_ALTERNATES["go.forward"],
});

const FILE_MENU = t({ context: "menu title", note: "Title of the menu containing Close Window." })`File`;
export const FILES_MENUS: readonly MenuBarMenu[] = [{ title: FILE_MENU, items: [role("close")] }];
export const BROWSER_MENUS: readonly MenuBarMenu[] = [
  { title: FILE_MENU, items: [item(NewWindow), item(NewFolder), item(Open), separator, item(MoveToTrash), separator, role("close")] },
  { title: t({ context: "menu title" })`Edit`, items: [role("undo"), separator, role("copy"), role("paste"), separator, item(Find)] },
];
