import { Back, command, defineShortcuts, Forward, SelectAll, STANDARD_SHORTCUTS } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const Open = command("file.open", { title: t`Open` });
export const EnclosingFolder = command("go.enclosingFolder", { title: t`Enclosing Folder` });

export const FILES_KEYMAP = defineShortcuts([Open, Back, Forward, EnclosingFolder, SelectAll], {
  "file.open": "Mod+O",
  "go.back": STANDARD_SHORTCUTS["go.back"],
  "go.forward": STANDARD_SHORTCUTS["go.forward"],
  "go.enclosingFolder": "Mod+Up",
  "edit.selectAll": "Mod+A",
}, {
  "file.open": "Mod+Down",
});
