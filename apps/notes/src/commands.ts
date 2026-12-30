import { command, defineShortcuts } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const NewNote = command("file.newNote", { title: t`New Note` });

export const NOTES_KEYMAP = defineShortcuts([NewNote], {
  "file.newNote": "Mod+N",
});
