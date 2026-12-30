import {
  Back, CloseQuickLook, CloseWindow, command, defineShortcuts, Forward, item, role, SelectAll, separator, ShowQuickLook,
  STANDARD_ALTERNATES, STANDARD_SHORTCUTS, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const Open = command("file.open", { title: t`Open` });
export const NewWindow = command("file.newWindow", { title: t`New Window` });
export const NewFolder = command("file.newFolder", { title: t`New Folder` });
export const CopyTo = command("file.copyTo", { title: t`Copy To…` });
export const MoveTo = command("file.moveTo", { title: t`Move To…` });
export const Rename = command("file.rename", { title: t`Rename` });
export const EnclosingFolder = command("go.enclosingFolder", { title: t`Enclosing Folder` });

export const FILES_KEYMAP = defineShortcuts([
  Open, NewWindow, NewFolder, CopyTo, MoveTo, Rename, Back, Forward, EnclosingFolder, SelectAll, CloseWindow, ShowQuickLook, CloseQuickLook,
], {
  "file.open": "Mod+O",
  "file.newWindow": { key: "n", modifiers: ["mod"], doesRepeat: false },
  "file.newFolder": "Mod+Shift+N",
  "file.copyTo": "none",
  "file.moveTo": "none",
  "file.rename": "Enter",
  "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"],
  "file.closeQuickLook": STANDARD_SHORTCUTS["file.closeQuickLook"],
  "go.back": STANDARD_SHORTCUTS["go.back"],
  "go.forward": STANDARD_SHORTCUTS["go.forward"],
  "go.enclosingFolder": "Mod+Up",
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
  { title: FILE_MENU, items: [item(NewWindow), item(NewFolder), separator, item(CopyTo), item(MoveTo), separator, role("close")] },
];
