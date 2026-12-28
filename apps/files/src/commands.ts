import {
  Back, CloseQuickLook, CloseWindow, command, defineShortcuts, Forward, role, SelectAll, ShowQuickLook,
  STANDARD_ALTERNATES, STANDARD_SHORTCUTS, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const Open = command("file.open", { title: t`Open` });
export const EnclosingFolder = command("go.enclosingFolder", { title: t`Enclosing Folder` });

export const FILES_KEYMAP = defineShortcuts([Open, Back, Forward, EnclosingFolder, SelectAll, CloseWindow, ShowQuickLook, CloseQuickLook], {
  "file.open": "Mod+O",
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

export const FILES_MENUS: readonly MenuBarMenu[] = [
  {
    title: t({ context: "menu title", note: "Title of the menu containing Close Window." })`File`,
    items: [role("close")],
  },
];
