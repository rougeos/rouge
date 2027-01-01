import {
  CloseWindow, command, Copy, Cut, defineShortcuts, item, Paste, Quit, Redo, role, SelectAll, separator,
  STANDARD_ALTERNATES, STANDARD_SHORTCUTS, Undo, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const NewNote = command("file.newNote", { title: t`New Note` });

export const Find = command("edit.find", { title: t`Find` });

export const NOTES_KEYMAP = defineShortcuts([NewNote, Find, Undo, Redo, Cut, Copy, Paste, SelectAll, CloseWindow, Quit], {
  "file.newNote": "Mod+N",
  "edit.find": "Mod+F",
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
];
