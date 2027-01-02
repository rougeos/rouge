import {
  Back, CloseQuickLook, CloseWindow, command, Copy, Cut, defineShortcuts, Find, Paste, Forward, item, NextPage, PreviousPage, role, SelectAll,
  separator, SHARED_SHORTCUTS, ShowQuickLook, STANDARD_ALTERNATES, STANDARD_SHORTCUTS, ToggleSidebar, Undo, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const Open = command("file.open", { title: t`Open` });
export const OpenWith = command("file.openWith", { title: t`Open With…` });
export const NewWindow = command("file.newWindow", { title: t`New Window` });
export const NewFolder = command("file.newFolder", { title: t`New Folder` });
export const Rename = command("file.rename", { title: t`Rename` });
export const MoveToTrash = command("file.moveToTrash", { title: t`Move to Trash` });
export const DeleteImmediately = command("file.deleteImmediately", { title: t`Delete Immediately…` });
export const EnclosingFolder = command("go.enclosingFolder", { title: t`Enclosing Folder` });
// T2985. The places of the Go menu.
export const GoHome = command("go.home", { title: t`Home` });
export const GoFiles = command("go.files", { title: t`Files` });
export const GoApps = command("go.apps", { title: t`Apps` });
export const GoTrash = command("go.trash", { title: t`Trash` });
export const PutBack = command("file.putBack", { title: t`Put Back` });
export const EmptyTrash = command("file.emptyTrash", { title: t`Empty Trash…` });
export const Eject = command("file.eject", { title: t`Eject` });
export const ViewAsIcons = command("view.asIcons", { title: t`as Icons` });
export const ViewAsList = command("view.asList", { title: t`as List` });
export const ViewAsColumns = command("view.asColumns", { title: t`as Columns` });

const COMMANDS = [
  Open, NewWindow, NewFolder, Find, Rename, MoveToTrash, DeleteImmediately, Back, Forward, EnclosingFolder, Undo, Copy, Paste, SelectAll, CloseWindow,
  ShowQuickLook, CloseQuickLook, PreviousPage, NextPage,
] as const;

const SHORTCUTS = {
  "file.open": "Mod+O",
  "file.newWindow": { key: "n", modifiers: ["mod"], doesRepeat: false },
  "file.newFolder": "Mod+Shift+N",
  "edit.find": SHARED_SHORTCUTS["edit.find"],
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
} as const;

const ALTERNATES = {
  "file.open": "Mod+Down",
  "go.back": STANDARD_ALTERNATES["go.back"],
  "go.forward": STANDARD_ALTERNATES["go.forward"],
} as const;

/** The keys of every window of Files: Open and Save dialogs and the transfer window too. */
export const FILES_KEYMAP = defineShortcuts(COMMANDS, SHORTCUTS, ALTERNATES);

/** The browser window's own keys as well. A key that deletes or moves acts once a press. */
export const BROWSER_KEYMAP = defineShortcuts([
  ...COMMANDS, OpenWith, Cut, ToggleSidebar, GoHome, GoFiles, GoApps, GoTrash, PutBack, EmptyTrash, Eject, ViewAsIcons, ViewAsList, ViewAsColumns,
], {
  ...SHORTCUTS,
  "file.openWith": "none",
  "edit.cut": STANDARD_SHORTCUTS["edit.cut"],
  "view.toggleSidebar": SHARED_SHORTCUTS["view.toggleSidebar"],
  "go.home": "Mod+Shift+H",
  "go.files": "none",
  "go.apps": "Mod+Shift+A",
  "go.trash": "none",
  "file.putBack": { key: "Backspace", modifiers: ["mod"], doesRepeat: false },
  "file.emptyTrash": { key: "Backspace", modifiers: ["shift", "mod"], doesRepeat: false },
  "file.eject": { key: "e", modifiers: ["mod"], doesRepeat: false },
  "view.asIcons": "Mod+1",
  "view.asList": "Mod+2",
  "view.asColumns": "Mod+3",
}, ALTERNATES);

const FILE_MENU = t({ context: "menu title", note: "Title of the menu containing Close Window." })`File`;
export const FILES_MENUS: readonly MenuBarMenu[] = [{ title: FILE_MENU, items: [role("close")] }];
export const BROWSER_MENUS: readonly MenuBarMenu[] = [
  {
    title: FILE_MENU,
    items: [
      item(NewWindow), item(NewFolder), item(Open), item(OpenWith), item(Rename), separator,
      item(MoveToTrash), item(PutBack), item(DeleteImmediately), item(EmptyTrash), separator,
      item(Eject), separator, role("close"),
    ],
  },
  {
    title: t({ context: "menu title" })`Edit`,
    items: [role("undo"), separator, role("cut"), role("copy"), role("paste"), role("selectAll"), separator, item(Find)],
  },
  { title: t({ context: "menu title" })`View`, items: [item(ViewAsIcons), item(ViewAsList), item(ViewAsColumns), separator, item(ToggleSidebar)] },
  {
    title: t({ context: "menu title" })`Go`,
    items: [item(Back), item(Forward), item(EnclosingFolder), separator, item(GoHome), item(GoFiles), item(GoApps), item(GoTrash)],
  },
];
