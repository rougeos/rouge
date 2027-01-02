import {
  CloseWindow, command, Copy, Cut, defineShortcuts, Find, item, Paste, Quit, Redo, role, SelectAll, separator,
  SHARED_SHORTCUTS, STANDARD_ALTERNATES, STANDARD_SHORTCUTS, ToggleSidebar, Undo, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const NewNote = command("file.newNote", { title: t`New Note` });

export const Checklist = command("format.checklist", { title: t`Checklist` });

export const NOTES_KEYMAP = defineShortcuts([NewNote, Find, Checklist, ToggleSidebar, Undo, Redo, Cut, Copy, Paste, SelectAll, CloseWindow, Quit], {
  "file.newNote": "Mod+N",
  "edit.find": SHARED_SHORTCUTS["edit.find"],
  "format.checklist": "Shift+Mod+L",
  "view.toggleSidebar": SHARED_SHORTCUTS["view.toggleSidebar"],
  "edit.undo": STANDARD_SHORTCUTS["edit.undo"],
  "edit.redo": STANDARD_SHORTCUTS["edit.redo"],
  "edit.cut": STANDARD_SHORTCUTS["edit.cut"],
  "edit.copy": STANDARD_SHORTCUTS["edit.copy"],
  "edit.paste": STANDARD_SHORTCUTS["edit.paste"],
  "edit.selectAll": STANDARD_SHORTCUTS["edit.selectAll"],
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
}, {
  "edit.redo": STANDARD_ALTERNATES["edit.redo"],
});

export const NOTES_MENUS: readonly MenuBarMenu[] = [
  { title: t`Notes`, items: [role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [item(NewNote), role("close")] },
  {
    title: t({ context: "menu title" })`Edit`,
    items: [
      role("undo"), role("redo"), separator, role("cut"), role("copy"), role("paste"), role("selectAll"), separator,
      item(Find),
    ],
  },
  { title: t({ context: "menu title" })`Format`, items: [item(Checklist)] },
  { title: t({ context: "menu title" })`View`, items: [item(ToggleSidebar)] },
];
