import { command, defineShortcuts, SelectAll } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const Open = command("file.open", { title: t`Open` });
export const Back = command("go.back", { title: t`Back` });
export const Forward = command("go.forward", { title: t`Forward` });
export const EnclosingFolder = command("go.enclosingFolder", { title: t`Enclosing Folder` });

export const FILES_KEYMAP = defineShortcuts([Open, Back, Forward, EnclosingFolder, SelectAll], {
  "file.open": "Mod+O",
  "go.back": "Mod+[",
  "go.forward": "Mod+]",
  "go.enclosingFolder": "Mod+Up",
  "edit.selectAll": "Mod+A",
}, {
  "file.open": "Mod+Down",
});
