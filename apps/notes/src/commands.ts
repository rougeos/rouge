import {
  CloseWindow, command, defineShortcuts, item, Quit, role, STANDARD_SHORTCUTS, type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const NewNote = command("file.newNote", { title: t`New Note` });

export const NOTES_KEYMAP = defineShortcuts([NewNote, CloseWindow, Quit], {
  "file.newNote": "Mod+N",
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
});

export const NOTES_MENUS: readonly MenuBarMenu[] = [
  { title: t`Notes`, items: [role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [item(NewNote), role("close")] },
];
